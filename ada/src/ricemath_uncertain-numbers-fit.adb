--  Native floating-point arithmetic cannot be proved in SPARK.

package body Ricemath_Uncertain.Numbers.Fit
  with SPARK_Mode => Off
is
   Max_Iter : constant := 1000;
   Tol      : constant Real := 1.0e-14;

   function Fail (C : Fit_Error) return Fit_Result
   is (Success => False, P => 0, Cov_Len => 0, Error => C);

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

   function All_Finite (V : Real_Array) return Boolean;
   function All_Finite (V : Real_Array) return Boolean is
   begin
      for E of V loop
         if not Finite (E) then
            return False;
         end if;
      end loop;
      return True;
   end All_Finite;

   function All_Positive (V : Real_Array) return Boolean;
   function All_Positive (V : Real_Array) return Boolean is
   begin
      for E of V loop
         if not (Finite (E) and then E > 0.0) then
            return False;
         end if;
      end loop;
      return True;
   end All_Positive;

   function Ipow (X : Real; N : Natural) return Real;
   function Ipow (X : Real; N : Natural) return Real is
      R : Real := 1.0;
   begin
      for K in 1 .. N loop
         R := R * X;
      end loop;
      return R;
   end Ipow;

   --  Zero-based indexing of an array with any bounds.
   function At_I (A : Real_Array; I : Natural) return Real
   is (A (A'First + I));

   function Done
     (Params, Cov : Real_Array; Chi2 : Real; N, P : Natural; Scale : Boolean)
      return Fit_Result;
   function Done
     (Params, Cov : Real_Array; Chi2 : Real; N, P : Natural; Scale : Boolean)
      return Fit_Result
   is
      Dof    : constant Natural := N - P;
      Factor : Real := 1.0;
      Out_C  : Real_Array (1 .. P * P);
   begin
      for K in Out_C'Range loop
         Out_C (K) := At_I (Cov, K - 1);
      end loop;
      if Scale then
         if Dof = 0 then
            return Fail (No_Degrees_Of_Freedom);
         end if;
         Factor := Chi2 / Real (Dof);
         for K in Out_C'Range loop
            Out_C (K) := Out_C (K) * Factor;
         end loop;
      end if;
      return
        (Success => True,
         P       => P,
         Cov_Len => P * P,
         Params  => [for K in 1 .. P => At_I (Params, K - 1)],
         Cov     => Out_C,
         Chi2    => Chi2,
         Dof     => Dof,
         Scale   => Factor);
   end Done;

   --  Lower Cholesky factor in place (zero-based, n by n).
   procedure Cholesky_Factor
     (A : in out Real_Array; N : Natural; Ok : out Boolean);
   procedure Cholesky_Factor
     (A : in out Real_Array; N : Natural; Ok : out Boolean) is
   begin
      Ok := False;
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
                     return;
                  end if;
                  A (I * N + I) := Scalar.Sqrt (S);
               else
                  A (I * N + J) := S / A (J * N + J);
               end if;
            end;
         end loop;
      end loop;
      Ok := True;
   end Cholesky_Factor;

   procedure Chol_Solve (L : Real_Array; N : Natural; V : in out Real_Array);
   procedure Chol_Solve (L : Real_Array; N : Natural; V : in out Real_Array) is
      S : Real;
   begin
      for I in 0 .. N - 1 loop
         S := V (I);
         for K in 0 .. I - 1 loop
            S := S - L (I * N + K) * V (K);
         end loop;
         V (I) := S / L (I * N + I);
      end loop;
      for I in reverse 0 .. N - 1 loop
         S := V (I);
         for K in I + 1 .. N - 1 loop
            S := S - L (K * N + I) * V (K);
         end loop;
         V (I) := S / L (I * N + I);
      end loop;
   end Chol_Solve;

   procedure Solve_Normal
     (A      : in out Real_Array;
      P      : Natural;
      Params : in out Real_Array;
      Cov    : in out Real_Array;
      Ok     : out Boolean);
   procedure Solve_Normal
     (A      : in out Real_Array;
      P      : Natural;
      Params : in out Real_Array;
      Cov    : in out Real_Array;
      Ok     : out Boolean)
   is
      Row : Real_Array (0 .. P - 1);
   begin
      Cholesky_Factor (A, P, Ok);
      if not Ok then
         return;
      end if;
      Chol_Solve (A, P, Params);
      for J in 0 .. P - 1 loop
         Row := [others => 0.0];
         Row (J) := 1.0;
         Chol_Solve (A, P, Row);
         for K in 0 .. P - 1 loop
            Cov (J * P + K) := Row (K);
         end loop;
      end loop;
      Ok := All_Finite (Params) and then All_Finite (Cov);
   end Solve_Normal;

   type Core is record
      A, B, Stt, Xbar, Sw : Real;
      Ok                  : Boolean;
   end record;

   function Wline_Core (X, Y, Sy : Real_Array) return Core;
   function Wline_Core (X, Y, Sy : Real_Array) return Core is
      Sw, Sx, Sy_S, Stt, Sty, W, T : Real := 0.0;
      Xbar, Ybar, B                : Real;
      N                            : constant Natural := X'Length;
   begin
      for I in 0 .. N - 1 loop
         W := 1.0 / (At_I (Sy, I) * At_I (Sy, I));
         Sw := Sw + W;
         Sx := Sx + W * At_I (X, I);
         Sy_S := Sy_S + W * At_I (Y, I);
      end loop;
      Xbar := Sx / Sw;
      Ybar := Sy_S / Sw;
      for I in 0 .. N - 1 loop
         W := 1.0 / (At_I (Sy, I) * At_I (Sy, I));
         T := At_I (X, I) - Xbar;
         Stt := Stt + W * T * T;
         Sty := Sty + W * T * (At_I (Y, I) - Ybar);
      end loop;
      if not (Stt > 0.0 and then Finite (Stt) and then Finite (Sw)) then
         return (0.0, 0.0, 0.0, 0.0, 0.0, False);
      end if;
      B := Sty / Stt;
      return (Ybar - B * Xbar, B, Stt, Xbar, Sw, True);
   end Wline_Core;

   function Fit_Line_Weighted
     (X, Y, Sy : Real_Array; Scale_By_Reduced_Chi2 : Boolean := False)
      return Fit_Result
   is
      N    : constant Natural := X'Length;
      Chi2 : Real := 0.0;
      R    : Real;
   begin
      if Y'Length /= N or else Sy'Length /= N then
         return Fail (Dimension_Mismatch);
      elsif N < 2 then
         return Fail (Too_Few_Points);
      elsif not (All_Finite (X) and then All_Finite (Y)) then
         return Fail (Non_Finite);
      elsif not All_Positive (Sy) then
         return Fail (Invalid_Uncertainty);
      end if;
      declare
         C : constant Core := Wline_Core (X, Y, Sy);
      begin
         if not C.Ok then
            return Fail (Singular);
         end if;
         for I in 0 .. N - 1 loop
            R := (At_I (Y, I) - C.A - C.B * At_I (X, I)) / At_I (Sy, I);
            Chi2 := Chi2 + R * R;
         end loop;
         return
           Done
             ([C.A, C.B],
              [1.0 / C.Sw + C.Xbar * C.Xbar / C.Stt,
               -C.Xbar / C.Stt,
               -C.Xbar / C.Stt,
               1.0 / C.Stt],
              Chi2,
              N,
              2,
              Scale_By_Reduced_Chi2);
      end;
   end Fit_Line_Weighted;

   --  A success value with no parameters means the input is valid.
   function York_Check (X, Y, Sx, Sy, Rho : Real_Array) return Fit_Result;
   function York_Check (X, Y, Sx, Sy, Rho : Real_Array) return Fit_Result is
      N : constant Natural := X'Length;
   begin
      if Y'Length /= N
        or else Sx'Length /= N
        or else Sy'Length /= N
        or else (Rho'Length /= 0 and then Rho'Length /= N)
      then
         return Fail (Dimension_Mismatch);
      elsif N < 2 then
         return Fail (Too_Few_Points);
      elsif not (All_Finite (X)
                 and then All_Finite (Y)
                 and then All_Finite (Sx)
                 and then All_Finite (Sy))
      then
         return Fail (Non_Finite);
      elsif not All_Positive (Sy) then
         return Fail (Invalid_Uncertainty);
      end if;
      for E of Sx loop
         if E < 0.0 then
            return Fail (Invalid_Uncertainty);
         end if;
      end loop;
      for E of Rho loop
         if not (Finite (E) and then E > -1.0 and then E < 1.0) then
            return Fail (Invalid_Uncertainty);
         end if;
      end loop;
      return (Success => True, P => 0, Cov_Len => 0, others => <>);
   end York_Check;

   function Fit_Line_York
     (X, Y, Sx, Sy, Rho : Real_Array; Scale_By_Reduced_Chi2 : Boolean := False)
      return Fit_Result
   is
      Check : constant Fit_Result := York_Check (X, Y, Sx, Sy, Rho);
      N     : constant Natural := X'Length;

      function R_Of (I : Natural) return Real
      is (if Rho'Length = 0 then 0.0 else At_I (Rho, I));
      function V_Of (I : Natural; B : Real) return Real
      is (At_I (Sy, I)
          * At_I (Sy, I)
          + B * B * At_I (Sx, I) * At_I (Sx, I)
          - 2.0 * B * R_Of (I) * At_I (Sx, I) * At_I (Sy, I));

      procedure Means (B : Real; Xbar, Ybar : out Real);
      procedure Means (B : Real; Xbar, Ybar : out Real) is
         Sw, Swx, Swy, W : Real := 0.0;
      begin
         for I in 0 .. N - 1 loop
            W := 1.0 / V_Of (I, B);
            Sw := Sw + W;
            Swx := Swx + W * At_I (X, I);
            Swy := Swy + W * At_I (Y, I);
         end loop;
         Xbar := Swx / Sw;
         Ybar := Swy / Sw;
      end Means;

      --  One step of the slope iteration.
      function Next_Slope (B : Real) return Real;
      function Next_Slope (B : Real) return Real is
         Xbar, Ybar, Num, Den, W, U, V, Res, C, Beta : Real;
      begin
         Means (B, Xbar, Ybar);
         Num := 0.0;
         Den := 0.0;
         for I in 0 .. N - 1 loop
            W := 1.0 / V_Of (I, B);
            U := At_I (X, I) - Xbar;
            V := At_I (Y, I) - Ybar;
            Res := V - B * U;
            C :=
              B
              * At_I (Sx, I)
              * At_I (Sx, I)
              - R_Of (I) * At_I (Sx, I) * At_I (Sy, I);
            Beta := U + W * Res * C;
            Num := Num + W * Beta * V;
            Den := Den + W * Beta * U;
         end loop;
         return Num / Den;
      end Next_Slope;

      B, Next, Xbar, Ybar, A : Real;
      Converged              : Boolean := False;
      Haa, Hab, Hbb, Chi2    : Real := 0.0;
      Det                    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         C : constant Core := Wline_Core (X, Y, Sy);
      begin
         if not C.Ok then
            return Fail (Singular);
         end if;
         B := C.B;
      end;
      for Step in 1 .. Max_Iter loop
         Next := Next_Slope (B);
         if not Finite (Next) then
            return Fail (Singular);
         end if;
         Converged := abs (Next - B) <= Tol * (abs Next + abs B);
         B := Next;
         exit when Converged;
      end loop;
      if not Converged then
         return Fail (No_Convergence);
      end if;
      Means (B, Xbar, Ybar);
      A := Ybar - B * Xbar;
      for I in 0 .. N - 1 loop
         declare
            W   : constant Real := 1.0 / V_Of (I, B);
            R   : constant Real := At_I (Y, I) - A - B * At_I (X, I);
            Sxx : constant Real := At_I (Sx, I) * At_I (Sx, I);
            Xi  : constant Real := At_I (X, I);
            Dv  : constant Real :=
              2.0 * B * Sxx - 2.0 * R_Of (I) * At_I (Sx, I) * At_I (Sy, I);
            Ddv : constant Real := 2.0 * Sxx;
         begin
            Chi2 := Chi2 + R * R * W;
            Haa := Haa + 2.0 * W;
            Hab := Hab + 2.0 * (W * Xi + Dv * W * W * R);
            Hbb :=
              Hbb
              + 2.0 * W * Xi * Xi
              + 4.0 * Dv * W * W * Xi * R
              + W * W * R * R * (2.0 * Dv * Dv * W - Ddv);
         end;
      end loop;
      Det := Haa * Hbb - Hab * Hab;
      if not (Det > 0.0 and then Haa > 0.0 and then Finite (Det)) then
         return Fail (Singular);
      end if;
      return
        Done
          ([A, B],
           [2.0 * Hbb / Det,
            -2.0 * Hab / Det,
            -2.0 * Hab / Det,
            2.0 * Haa / Det],
           Chi2,
           N,
           2,
           Scale_By_Reduced_Chi2);
   end Fit_Line_York;

   function Fit_Polynomial
     (X, Y, Sy              : Real_Array;
      Degree                : Natural;
      Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result
   is
      N       : constant Natural := X'Length;
      P       : constant Natural := Degree + 1;
      A       : Real_Array (0 .. P * P - 1) := [others => 0.0];
      Params  : Real_Array (0 .. P - 1) := [others => 0.0];
      Cov     : Real_Array (0 .. P * P - 1) := [others => 0.0];
      Ok      : Boolean;
      Chi2    : Real := 0.0;
      W, F, R : Real;
   begin
      if Y'Length /= N or else Sy'Length /= N then
         return Fail (Dimension_Mismatch);
      elsif N < P then
         return Fail (Too_Few_Points);
      elsif not (All_Finite (X) and then All_Finite (Y)) then
         return Fail (Non_Finite);
      elsif not All_Positive (Sy) then
         return Fail (Invalid_Uncertainty);
      end if;
      for I in 0 .. N - 1 loop
         W := 1.0 / (At_I (Sy, I) * At_I (Sy, I));
         for J in 0 .. P - 1 loop
            Params (J) := Params (J) + W * Ipow (At_I (X, I), J) * At_I (Y, I);
            for K in 0 .. P - 1 loop
               A (J * P + K) := A (J * P + K) + W * Ipow (At_I (X, I), J + K);
            end loop;
         end loop;
      end loop;
      Solve_Normal (A, P, Params, Cov, Ok);
      if not Ok then
         return Fail (Singular);
      end if;
      for I in 0 .. N - 1 loop
         F := 0.0;
         for J in reverse 0 .. P - 1 loop
            F := F * At_I (X, I) + Params (J);
         end loop;
         R := (At_I (Y, I) - F) / At_I (Sy, I);
         Chi2 := Chi2 + R * R;
      end loop;
      return Done (Params, Cov, Chi2, N, P, Scale_By_Reduced_Chi2);
   end Fit_Polynomial;

   function Fit_Linear_Model
     (Design                : Real_Array;
      P                     : Positive;
      Y, Sy                 : Real_Array;
      Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result
   is
      N       : constant Natural := Y'Length;
      A       : Real_Array (0 .. P * P - 1) := [others => 0.0];
      Params  : Real_Array (0 .. P - 1) := [others => 0.0];
      Cov     : Real_Array (0 .. P * P - 1) := [others => 0.0];
      Ok      : Boolean;
      Chi2    : Real := 0.0;
      W, F, R : Real;
   begin
      if Sy'Length /= N or else Design'Length /= N * P then
         return Fail (Dimension_Mismatch);
      elsif N < P then
         return Fail (Too_Few_Points);
      elsif not (All_Finite (Design) and then All_Finite (Y)) then
         return Fail (Non_Finite);
      elsif not All_Positive (Sy) then
         return Fail (Invalid_Uncertainty);
      end if;
      for I in 0 .. N - 1 loop
         W := 1.0 / (At_I (Sy, I) * At_I (Sy, I));
         for J in 0 .. P - 1 loop
            Params (J) :=
              Params (J) + W * At_I (Design, I * P + J) * At_I (Y, I);
            for K in 0 .. P - 1 loop
               A (J * P + K) :=
                 A (J * P + K)
                 + W * At_I (Design, I * P + J) * At_I (Design, I * P + K);
            end loop;
         end loop;
      end loop;
      Solve_Normal (A, P, Params, Cov, Ok);
      if not Ok then
         return Fail (Singular);
      end if;
      for I in 0 .. N - 1 loop
         F := 0.0;
         for J in 0 .. P - 1 loop
            F := F + At_I (Design, I * P + J) * Params (J);
         end loop;
         R := (At_I (Y, I) - F) / At_I (Sy, I);
         Chi2 := Chi2 + R * R;
      end loop;
      return Done (Params, Cov, Chi2, N, P, Scale_By_Reduced_Chi2);
   end Fit_Linear_Model;

   function Fit_Gls
     (Design                : Real_Array;
      P                     : Positive;
      Y, Cov_Y              : Real_Array;
      Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result
   is
      N          : constant Natural := Y'Length;
      L          : Real_Array (0 .. N * N - 1) := [others => 0.0];
      Z          : Real_Array (0 .. N * P - 1) := [others => 0.0];
      Zy         : Real_Array (0 .. N - 1) := [others => 0.0];
      A          : Real_Array (0 .. P * P - 1) := [others => 0.0];
      Params     : Real_Array (0 .. P - 1) := [others => 0.0];
      Cov        : Real_Array (0 .. P * P - 1) := [others => 0.0];
      Ok         : Boolean;
      Chi2       : Real := 0.0;
      S, T, F, R : Real;
   begin
      if Cov_Y'Length /= N * N or else Design'Length /= N * P then
         return Fail (Dimension_Mismatch);
      elsif N < P then
         return Fail (Too_Few_Points);
      elsif not (All_Finite (Design)
                 and then All_Finite (Y)
                 and then All_Finite (Cov_Y))
      then
         return Fail (Non_Finite);
      end if;
      for K in L'Range loop
         L (K) := At_I (Cov_Y, K);
      end loop;
      Cholesky_Factor (L, N, Ok);
      if not Ok then
         return Fail (Not_Positive_Definite);
      end if;
      for I in 0 .. N - 1 loop
         S := At_I (Y, I);
         for K in 0 .. I - 1 loop
            S := S - L (I * N + K) * Zy (K);
         end loop;
         Zy (I) := S / L (I * N + I);
         for J in 0 .. P - 1 loop
            T := At_I (Design, I * P + J);
            for K in 0 .. I - 1 loop
               T := T - L (I * N + K) * Z (K * P + J);
            end loop;
            Z (I * P + J) := T / L (I * N + I);
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         for J in 0 .. P - 1 loop
            Params (J) := Params (J) + Z (I * P + J) * Zy (I);
            for K in 0 .. P - 1 loop
               A (J * P + K) := A (J * P + K) + Z (I * P + J) * Z (I * P + K);
            end loop;
         end loop;
      end loop;
      Solve_Normal (A, P, Params, Cov, Ok);
      if not Ok then
         return Fail (Singular);
      end if;
      for I in 0 .. N - 1 loop
         F := 0.0;
         for J in 0 .. P - 1 loop
            F := F + Z (I * P + J) * Params (J);
         end loop;
         R := Zy (I) - F;
         Chi2 := Chi2 + R * R;
      end loop;
      return Done (Params, Cov, Chi2, N, P, Scale_By_Reduced_Chi2);
   end Fit_Gls;

   function Line_Predict (Params, Cov : Real_Array; X : Real) return Prediction
   is
      Var : constant Real :=
        At_I (Cov, 0)
        + X * (At_I (Cov, 1) + At_I (Cov, 2))
        + X * X * At_I (Cov, 3);
      SD  : Real;
      OK  : Boolean;
   begin
      if Finite (Var) then
         SD := Scalar.Sqrt (Real'Max (Var, 0.0));
      else
         --  The plain sum overflowed: rescale; the plain value (NaN or Inf) when that fails.
         SD := Scaled_Quadratic_SD ([1.0, X], Cov, OK);
         if not OK then
            SD := Var;
         end if;
      end if;
      return (Value => At_I (Params, 0) + At_I (Params, 1) * X, Std_Dev => SD);
   end Line_Predict;

   function Fit_Parameters (Params, Cov : Real_Array) return Values_Result is
      P : constant Natural := Params'Length;
      M : Matrix (1 .. P, 1 .. P);
   begin
      if Cov'Length /= P * P then
         return
           (Success => False,
            Kind    => Dimension_Mismatch,
            Failure => (Kind => Dimension_Mismatch, Message_Length => 0));
      end if;
      for I in 0 .. P - 1 loop
         for J in 0 .. P - 1 loop
            M (I + 1, J + 1) := At_I (Cov, I * P + J);
         end loop;
      end loop;
      return Correlated_Values ([for K in 0 .. P - 1 => At_I (Params, K)], M);
   end Fit_Parameters;
end Ricemath_Uncertain.Numbers.Fit;
