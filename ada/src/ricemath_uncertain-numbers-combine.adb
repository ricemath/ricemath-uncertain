--  Native floating-point arithmetic cannot be proved in SPARK.

package body Ricemath_Uncertain.Numbers.Combine
  with SPARK_Mode => Off
is
   function Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   --  Standard deviation sqrt(sum_ij g_i g_j w_ij) for a sum that overflowed.
   --  G: slope times deviation per input; W: n by n row-major weights. Zero terms add
   --  nothing. Uses g_i/m, m = largest |g_i|, times m. OK is False when not finite.
   function Scaled_Quadratic_SD
     (G, W : Real_Array; OK : out Boolean) return Real;
   function Scaled_Quadratic_SD
     (G, W : Real_Array; OK : out Boolean) return Real
   is
      M   : Real := 0.0;
      Sum : Real := 0.0;
      N   : constant Natural := G'Length;
   begin
      OK := False;
      for I in G'Range loop
         if not Finite (G (I)) then
            return 0.0;
         end if;
         M := Real'Max (M, abs G (I));
      end loop;
      if M = 0.0 then
         OK := True;
         return 0.0;
      end if;
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            if G (G'First + I) /= 0.0
              and then G (G'First + J) /= 0.0
              and then W (W'First + I * N + J) /= 0.0
            then
               Sum :=
                 Sum
                 + (G (G'First + I) / M)
                   * (G (G'First + J) / M)
                   * W (W'First + I * N + J);
            end if;
         end loop;
      end loop;
      if not Finite (Sum) then
         return 0.0;
      end if;
      OK := True;
      return M * Scalar.Sqrt (Real'Max (Sum, 0.0));
   end Scaled_Quadratic_SD;

   function Fail (E : Combine_Error) return Combine_Result
   is (Success => False, Error => E);

   function Ratio (Chi2 : Real; Dof : Natural) return Real
   is (if Dof = 0 then 1.0 else Scalar.Sqrt (Chi2 / Real (Dof)));

   --  Checks of the plain forms, in the order of the Rust function.
   function Check_U (Values, U : Real_Array) return Combine_Result;
   function Check_U (Values, U : Real_Array) return Combine_Result is
   begin
      if Values'Length = 0 or else U'Length = 0 then
         return Fail (Empty);
      elsif Values'Length /= U'Length then
         return Fail (Dimension_Mismatch);
      end if;
      for V of Values loop
         if not Finite (V) then
            return Fail (Non_Finite);
         end if;
      end loop;
      for S of U loop
         if not (Finite (S) and then S > 0.0) then
            return Fail (Invalid_Uncertainty);
         end if;
      end loop;
      return (Success => True, Stats => <>);
   end Check_U;

   function Plain
     (Values, U : Real_Array; Scaled : Boolean) return Combine_Result;
   function Plain
     (Values, U : Real_Array; Scaled : Boolean) return Combine_Result
   is
      Checked : constant Combine_Result := Check_U (Values, U);
      Sw      : Real := 0.0;
      Swx     : Real := 0.0;
      Chi2    : Real := 0.0;
      Mean    : Real;
   begin
      if not Checked.Success then
         return Checked;
      end if;
      for I in 0 .. Values'Length - 1 loop
         declare
            S : constant Real := U (U'First + I);
            W : constant Real := 1.0 / (S * S);
         begin
            Sw := Sw + W;
            Swx := Swx + W * Values (Values'First + I);
         end;
      end loop;
      Mean := Swx / Sw;
      for I in 0 .. Values'Length - 1 loop
         declare
            R : constant Real :=
              (Values (Values'First + I) - Mean) / U (U'First + I);
         begin
            Chi2 := Chi2 + R * R;
         end;
      end loop;
      declare
         Dof        : constant Natural := Values'Length - 1;
         U_Internal : constant Real := 1.0 / Scalar.Sqrt (Sw);
         Birge      : constant Real := Ratio (Chi2, Dof);
         Factor     : constant Real :=
           (if Scaled then Real'Max (Birge, 1.0) else Birge);
      begin
         return
           (Success => True,
            Stats   =>
              (Mean        => Mean,
               U_Internal  => U_Internal,
               Chi2        => Chi2,
               Dof         => Dof,
               Birge_Ratio => Birge,
               U_External  => U_Internal * Factor));
      end;
   end Plain;

   function Weighted_Mean (Values, U : Real_Array) return Combine_Result
   is (Plain (Values, U, False));

   function Weighted_Mean_Scaled (Values, U : Real_Array) return Combine_Result
   is (Plain (Values, U, True));

   --  Cholesky factor in place (lower triangle of the flat n by n matrix).
   function Cholesky (A : in out Real_Array; N : Natural) return Boolean;
   function Cholesky (A : in out Real_Array; N : Natural) return Boolean is
   begin
      for I in 0 .. N - 1 loop
         for J in 0 .. I loop
            declare
               S : Real := A (I * N + J);
            begin
               for K in 0 .. J - 1 loop
                  S := S - A (I * N + K) * A (J * N + K);
               end loop;
               if I = J then
                  if not (S > 0.0 and then Finite (S)) then
                     return False;
                  end if;
                  A (I * N + I) := Scalar.Sqrt (S);
               else
                  A (I * N + J) := S / A (J * N + J);
               end if;
            end;
         end loop;
      end loop;
      return True;
   end Cholesky;

   --  Solves L L**T x = V in place for the factor L.
   procedure Chol_Solve (L : Real_Array; N : Natural; V : in out Real_Array);
   procedure Chol_Solve (L : Real_Array; N : Natural; V : in out Real_Array) is
   begin
      for I in 0 .. N - 1 loop
         declare
            S : Real := V (I);
         begin
            for K in 0 .. I - 1 loop
               S := S - L (I * N + K) * V (K);
            end loop;
            V (I) := S / L (I * N + I);
         end;
      end loop;
      for I in reverse 0 .. N - 1 loop
         declare
            S : Real := V (I);
         begin
            for K in I + 1 .. N - 1 loop
               S := S - L (K * N + I) * V (K);
            end loop;
            V (I) := S / L (I * N + I);
         end;
      end loop;
   end Chol_Solve;

   --  Y receives V**-1 * 1, the unnormalised weights of the mean.
   function Correlated_Core
     (Values, Cov : Real_Array; Y : out Real_Array) return Combine_Result;
   function Correlated_Core
     (Values, Cov : Real_Array; Y : out Real_Array) return Combine_Result
   is
      N : constant Natural := Values'Length;
      L : Real_Array (0 .. N * N - 1) := [others => 0.0];
      Z : Real_Array (0 .. N - 1);
      X : Real_Array (0 .. N - 1);
   begin
      Y := [others => 0.0];
      if N = 0 then
         return Fail (Empty);
      elsif Cov'Length /= N * N or else Y'Length /= N then
         return Fail (Dimension_Mismatch);
      end if;
      for I in 0 .. N - 1 loop
         X (I) := Values (Values'First + I);
         if not Finite (X (I)) then
            return Fail (Non_Finite);
         end if;
      end loop;
      for I in 0 .. N * N - 1 loop
         L (I) := Cov (Cov'First + I);
         if not Finite (L (I)) then
            return Fail (Non_Finite);
         end if;
      end loop;
      if not Cholesky (L, N) then
         return Fail (Not_Positive_Definite);
      end if;
      declare
         Ones : Real_Array (0 .. N - 1) := [others => 1.0];
         Sy   : Real := 0.0;
         Sz   : Real := 0.0;
         Mean : Real;
         Chi2 : Real := 0.0;
      begin
         Chol_Solve (L, N, Ones);
         Z := X;
         Chol_Solve (L, N, Z);
         for E of Ones loop
            Sy := Sy + E;
         end loop;
         for E of Z loop
            Sz := Sz + E;
         end loop;
         Mean := Sz / Sy;
         for I in 0 .. N - 1 loop
            Z (I) := X (I) - Mean;
         end loop;
         --  chi2 = |L**-1 r|**2 with r = x - mean.
         for I in 0 .. N - 1 loop
            declare
               S : Real := Z (I);
            begin
               for K in 0 .. I - 1 loop
                  S := S - L (I * N + K) * Z (K);
               end loop;
               Z (I) := S / L (I * N + I);
               Chi2 := Chi2 + Z (I) * Z (I);
            end;
         end loop;
         for I in 0 .. N - 1 loop
            Y (Y'First + I) := Ones (I);
         end loop;
         declare
            Dof   : constant Natural := N - 1;
            U     : constant Real := 1.0 / Scalar.Sqrt (Sy);
            Birge : constant Real := Ratio (Chi2, Dof);
         begin
            return
              (Success => True,
               Stats   =>
                 (Mean        => Mean,
                  U_Internal  => U,
                  Chi2        => Chi2,
                  Dof         => Dof,
                  Birge_Ratio => Birge,
                  U_External  => U * Birge));
         end;
      end;
   end Correlated_Core;

   function Weighted_Mean_Correlated
     (Values, Cov : Real_Array) return Combine_Result
   is
      Y : Real_Array (1 .. Values'Length);
   begin
      return Correlated_Core (Values, Cov, Y);
   end Weighted_Mean_Correlated;

   function Weights_Of_Mean (U : Real_Array) return Weights_Result is
      N  : constant Natural := U'Length;
      W  : Real_Array (1 .. N);
      Sw : Real := 0.0;
   begin
      if N = 0 then
         return (Success => False, Count => 0, Error => Empty);
      end if;
      for S of U loop
         if not (Finite (S) and then S > 0.0) then
            return
              (Success => False, Count => 0, Error => Invalid_Uncertainty);
         end if;
      end loop;
      for I in 1 .. N loop
         W (I) := 1.0 / (U (U'First + I - 1) * U (U'First + I - 1));
         Sw := Sw + W (I);
      end loop;
      for E of W loop
         E := E / Sw;
      end loop;
      return (Success => True, Count => N, Weights => W);
   end Weights_Of_Mean;

   function Agrees_Within
     (A, U_A, B, U_B, Correlation, K : Real) return Agree_Result
   is
      function Bad_U (U : Real) return Boolean
      is (not (Finite (U) and then U > 0.0));
   begin
      --  Zero deviations are rejected here, so that overflow case cannot reach this sum.
      if not (Finite (A) and then Finite (B)) then
         return (Success => False, Error => Non_Finite);
      elsif Bad_U (U_A)
        or else Bad_U (U_B)
        or else not (Finite (Correlation) and then abs Correlation <= 1.0)
        or else not (Finite (K) and then K >= 0.0)
      then
         return (Success => False, Error => Invalid_Uncertainty);
      end if;
      declare
         Var : constant Real :=
           U_A * U_A + U_B * U_B - 2.0 * Correlation * U_A * U_B;
         SD  : Real;
         OK  : Boolean;
      begin
         if Finite (Var) then
            SD := Scalar.Sqrt (Real'Max (Var, 0.0));
         else
            --  The plain sum overflowed: rescale instead of clamping NaN to 0.
            SD :=
              Scaled_Quadratic_SD
                ([U_A, -U_B], [1.0, Correlation, Correlation, 1.0], OK);
            if not OK then
               return (Success => False, Error => Non_Finite);
            end if;
         end if;
         return (Success => True, Agrees => abs (A - B) <= K * SD);
      end;
   end Agrees_Within;

   function Weighted_Mean_Of
     (Values : Value_Vectors.Vector) return Mean_Of_Result
   is
      N : constant Natural := Natural (Values.Length);
   begin
      if N = 0 then
         return (Success => False, Error => Empty);
      end if;
      declare
         Cov  : constant Matrix := Covariance_Matrix (Values);
         Flat : Real_Array (0 .. N * N - 1);
         X    : Real_Array (0 .. N - 1);
         Y    : Real_Array (0 .. N - 1);
      begin
         for I in 1 .. N loop
            X (I - 1) := Nominal (Values (I - 1));
            for J in 1 .. N loop
               Flat ((I - 1) * N + J - 1) := Cov (I, J);
            end loop;
         end loop;
         declare
            R  : constant Combine_Result := Correlated_Core (X, Flat, Y);
            Sy : Real := 0.0;
         begin
            if not R.Success then
               return (Success => False, Error => R.Error);
            end if;
            for E of Y loop
               Sy := Sy + E;
            end loop;
            declare
               --  The sum changes its input count, so it lives in a vector.
               Out_Vector : Value_Vectors.Vector;
            begin
               Out_Vector.Append (Values (0) * (Y (0) / Sy));
               for I in 1 .. N - 1 loop
                  Out_Vector.Replace_Element
                    (0, Out_Vector (0) + Values (I) * (Y (I) / Sy));
               end loop;
               return (Success => True, Mean => Out_Vector, Stats => R.Stats);
            end;
         end;
      end;
   end Weighted_Mean_Of;
end Ricemath_Uncertain.Numbers.Combine;
