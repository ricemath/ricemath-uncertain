--  Native floating-point arithmetic cannot be proved in SPARK.

package body Ricemath_Uncertain.Numbers
  with SPARK_Mode => Off
is
   protected Id_Source is
      procedure Take (Id : out Var_Id; Valid : out Boolean);
   private
      Next : Var_Id := 0;
   end Id_Source;
   protected body Id_Source is
      procedure Take (Id : out Var_Id; Valid : out Boolean) is
      begin
         Id := Next;
         Valid := Next /= Var_Id'Last;
         if Valid then
            Next := Next + 1;
         end if;
      end Take;
   end Id_Source;
   function New_Input (Value, Sigma : Real) return Input_Result is
      Id    : Var_Id;
      Valid : Boolean;
   begin
      if Sigma /= Sigma or else Sigma < 0.0 then
         return (False, Invalid_Std_Dev, (Invalid_Std_Dev, 0));
      end if;
      Id_Source.Take (Id, Valid);
      if not Valid then
         return (False, Var_Id_Exhausted, (Var_Id_Exhausted, 0));
      end if;
      return (True, Invalid_Std_Dev, (1, Value, [Id], [1.0], [Sigma]));
   end New_Input;
   function Exact (Value : Real) return Uncertain
   is ((0, Value, [], [], []));
   function Nominal (X : Uncertain) return Real
   is (X.Nominal);
   function Derivatives (X : Uncertain) return Derivative_Array is
      R : Derivative_Array (1 .. X.Input_Count);
   begin
      for I in R'Range loop
         R (I) := (X.Ids (I), X.Derivatives (I));
      end loop;
      return R;
   end Derivatives;
   function Std_Dev (X : Uncertain) return Real is
      Norm : Real := 0.0;
   begin
      for I in 1 .. X.Input_Count loop
         declare
            T : constant Real := X.Derivatives (I) * X.Std_Devs (I);
         begin
            if Norm /= Norm or else T /= T then
               Norm := Scalar.NaN;
            else
               Norm := Scalar.Hypot (Norm, T);
            end if;
         end;
      end loop;
      return Norm;
   end Std_Dev;
   function Scaled (A, B : Uncertain; SA, SB : Real) return Real;
   function Scaled (A, B : Uncertain; SA, SB : Real) return Real is
      I, J : Positive := 1;
      Sum  : Real := 0.0;
   begin
      while I <= A.Input_Count and then J <= B.Input_Count loop
         if A.Ids (I) < B.Ids (J) then
            I := I + 1;
         elsif A.Ids (I) > B.Ids (J) then
            J := J + 1;
         else
            Sum :=
              Sum
              + (A.Derivatives (I) * A.Std_Devs (I) / SA)
                * (B.Derivatives (J) * B.Std_Devs (J) / SB);
            I := I + 1;
            J := J + 1;
         end if;
      end loop;
      return Sum;
   end Scaled;
   function Covariance (A, B : Uncertain) return Real
   is (Scaled (A, B, 1.0, 1.0));
   function Variance (X : Uncertain) return Real
   is (Covariance (X, X));
   function Correlation (A, B : Uncertain) return Real is
      SA : constant Real := Std_Dev (A);
      SB : constant Real := Std_Dev (B);
      R  : Real;
   begin
      if SA = 0.0 or else SB = 0.0 then
         return Scalar.NaN;
      end if;
      if abs SA < Scalar.Infinity
        and then A.Ids = B.Ids
        and then A.Derivatives = B.Derivatives
        and then A.Std_Devs = B.Std_Devs
      then
         return 1.0;
      end if;
      R := Covariance (A, B) / (SA * SB);
      if not (abs R < Scalar.Infinity) or else R = 0.0 then
         R := Scaled (A, B, SA, SB);
      end if;
      return (if R /= R then R else Real'Max (-1.0, Real'Min (1.0, R)));
   end Correlation;
   function Unary (X : Uncertain; E : Math.Evaluation) return Uncertain;
   function Unary (X : Uncertain; E : Math.Evaluation) return Uncertain is
      R : Uncertain := X;
   begin
      R.Nominal := E.Nominal;
      for D of R.Derivatives loop
         D := D * E.Left;
      end loop;
      return R;
   end Unary;
   function Combine (A, B : Uncertain; V, L, R : Real) return Uncertain;
   function Combine (A, B : Uncertain; V, L, R : Real) return Uncertain is
      Out_Value : Uncertain (A.Input_Count + B.Input_Count);
      I, J      : Positive := 1;
      Count     : Natural := 0;
      Id        : Var_Id;
      D, S      : Real;
   begin
      while I <= A.Input_Count or else J <= B.Input_Count loop
         if J > B.Input_Count
           or else (I <= A.Input_Count and then A.Ids (I) < B.Ids (J))
         then
            Id := A.Ids (I);
            D := L * A.Derivatives (I);
            S := A.Std_Devs (I);
            I := I + 1;
         elsif I > A.Input_Count or else B.Ids (J) < A.Ids (I) then
            Id := B.Ids (J);
            D := R * B.Derivatives (J);
            S := B.Std_Devs (J);
            J := J + 1;
         else
            Id := A.Ids (I);
            D := L * A.Derivatives (I) + R * B.Derivatives (J);
            S := A.Std_Devs (I);
            I := I + 1;
            J := J + 1;
         end if;
         if D /= 0.0 then
            Count := Count + 1;
            Out_Value.Ids (Count) := Id;
            Out_Value.Derivatives (Count) := D;
            Out_Value.Std_Devs (Count) := S;
         end if;
      end loop;
      return
        (Count,
         V,
         Out_Value.Ids (1 .. Count),
         Out_Value.Derivatives (1 .. Count),
         Out_Value.Std_Devs (1 .. Count));
   end Combine;
   function "+" (A, B : Uncertain) return Uncertain
   is (Combine (A, B, A.Nominal + B.Nominal, 1.0, 1.0));
   function "-" (A, B : Uncertain) return Uncertain
   is (Combine (A, B, A.Nominal - B.Nominal, 1.0, -1.0));
   function "*" (A, B : Uncertain) return Uncertain
   is (Combine (A, B, A.Nominal * B.Nominal, B.Nominal, A.Nominal));
   function "/" (A, B : Uncertain) return Uncertain
   is (Combine
         (A,
          B,
          A.Nominal / B.Nominal,
          1.0 / B.Nominal,
          -(A.Nominal / B.Nominal) / B.Nominal));
   function "-" (X : Uncertain) return Uncertain
   is (Combine (X, Exact (0.0), -X.Nominal, -1.0, 0.0));
   type Unary_Function is access function (X : Real) return Math.Evaluation;
   Functions :
     constant array (Unary_Operation range Exp .. Gamma) of Unary_Function :=
       [Math.D_Exp'Access,
        Math.D_Exp2'Access,
        Math.D_Exp_M1'Access,
        Math.D_Ln'Access,
        Math.D_Ln_1p'Access,
        Math.D_Log10'Access,
        Math.D_Log2'Access,
        Math.D_Sqrt'Access,
        Math.D_Cbrt'Access,
        Math.D_Sin'Access,
        Math.D_Cos'Access,
        Math.D_Tan'Access,
        Math.D_Asin'Access,
        Math.D_Acos'Access,
        Math.D_Atan'Access,
        Math.D_Sinh'Access,
        Math.D_Cosh'Access,
        Math.D_Tanh'Access,
        Math.D_Asinh'Access,
        Math.D_Acosh'Access,
        Math.D_Atanh'Access,
        Math.D_Abs'Access,
        Math.D_Erf'Access,
        Math.D_Erfc'Access,
        Math.D_Gamma'Access];
   function Apply (Op : Unary_Operation; X : Uncertain) return Uncertain is
   begin
      if Op = Negate then
         return -X;
      end if;
      return Unary (X, Functions (Op) (X.Nominal));
   end Apply;
   function Powf (X : Uncertain; P : Real) return Uncertain
   is (Unary (X, Math.D_Powf (X.Nominal, P)));
   function Log (X : Uncertain; Base : Real) return Uncertain
   is (Unary (X, Math.D_Log (X.Nominal, Base)));
   function Pow (X, P : Uncertain) return Uncertain is
      A : constant Uncertain := X;
      B : constant Uncertain := P;
      E : constant Math.Evaluation := Math.D_Pow (A.Nominal, B.Nominal);
   begin
      return Combine (A, B, E.Nominal, E.Left, E.Right);
   end Pow;
   function Atan2 (Y, X : Uncertain) return Uncertain is
      A : constant Uncertain := Y;
      B : constant Uncertain := X;
      E : constant Math.Evaluation := Math.D_Atan2 (A.Nominal, B.Nominal);
   begin
      return Combine (A, B, E.Nominal, E.Left, E.Right);
   end Atan2;
   function Hypot (X, Y : Uncertain) return Uncertain is
      A : constant Uncertain := X;
      B : constant Uncertain := Y;
      E : constant Math.Evaluation := Math.D_Hypot (A.Nominal, B.Nominal);
   begin
      return Combine (A, B, E.Nominal, E.Left, E.Right);
   end Hypot;
   function Covariance_Matrix (Values : Value_Vectors.Vector) return Matrix is
      Count : constant Natural := Natural (Values.Length);
      R     : Matrix (1 .. Count, 1 .. Count);
   begin
      for I in 1 .. Count loop
         for J in 1 .. I loop
            R (I, J) := Covariance (Values (I - 1), Values (J - 1));
            R (J, I) := R (I, J);
         end loop;
      end loop;
      return R;
   end Covariance_Matrix;
   function Bad (Kind : Error_Kind) return Values_Result;
   function Bad (Kind : Error_Kind) return Values_Result is
      E : Error (Kind, 0);
   begin
      return (False, Kind, E);
   end Bad;
   function Cholesky (Cov : Matrix; Lower : out Matrix) return Values_Result is
      Count                      : constant Natural := Cov'Length (1);
      Scale, Tolerance, Residual : Real := 0.0;
   begin
      Lower := [others => [others => 0.0]];
      if Cov'Length (2) /= Count then
         return Bad (Dimension_Mismatch);
      end if;
      for X of Cov loop
         if not (abs X < Scalar.Infinity) then
            return Bad (Non_Finite_Covariance);
         end if;
         Scale := Real'Max (Scale, abs X);
      end loop;
      Tolerance :=
        Real'Max (Scalar.Of_64 (1.0E-12), 64.0 * Real'Model_Epsilon) * Scale;
      for I in 1 .. Count loop
         for J in 1 .. I - 1 loop
            if abs (Cov (Cov'First (1) + I - 1, Cov'First (2) + J - 1)
                    - Cov (Cov'First (1) + J - 1, Cov'First (2) + I - 1))
              > Tolerance
            then
               return Bad (Not_Symmetric);
            end if;
         end loop;
      end loop;
      for I in 1 .. Count loop
         for J in 1 .. I loop
            Residual :=
              (if I = J
               then Cov (Cov'First (1) + I - 1, Cov'First (2) + I - 1)
               else
                 0.5
                 * Cov (Cov'First (1) + I - 1, Cov'First (2) + J - 1)
                 + 0.5 * Cov (Cov'First (1) + J - 1, Cov'First (2) + I - 1));
            for K in 1 .. J - 1 loop
               Residual := Residual - Lower (I, K) * Lower (J, K);
            end loop;
            if not (abs Residual < Scalar.Infinity) then
               return Bad (Not_Positive_Semidefinite);
            end if;
            if I = J then
               if Residual < -Tolerance then
                  return Bad (Not_Positive_Semidefinite);
               end if;
               Lower (I, J) := Scalar.Sqrt (Real'Max (Residual, 0.0));
            elsif Lower (J, J) = 0.0 then
               if abs Residual > Tolerance then
                  return Bad (Not_Positive_Semidefinite);
               end if;
            else
               Lower (I, J) := Residual / Lower (J, J);
               if not (abs Lower (I, J) < Scalar.Infinity) then
                  return Bad (Not_Positive_Semidefinite);
               end if;
            end if;
         end loop;
      end loop;
      return (True, Dimension_Mismatch, Value_Vectors.Empty_Vector);
   end Cholesky;
   function Correlated_Values
     (Means : Real_Array; Cov : Matrix) return Values_Result
   is
      Count : constant Natural := Means'Length;
   begin
      if Cov'Length (1) /= Count or else Cov'Length (2) /= Count then
         return Bad (Dimension_Mismatch);
      end if;
      declare
         Lower         : Matrix (1 .. Count, 1 .. Count);
         Bases, Values : Value_Vectors.Vector;
      begin
         declare
            Check : constant Values_Result := Cholesky (Cov, Lower);
         begin
            if not Check.Success then
               return Check;
            end if;
         end;
         for I in 1 .. Count loop
            declare
               Base : constant Input_Result := New_Input (0.0, 1.0);
            begin
               if not Base.Success then
                  return Bad (Base.Kind);
               end if;
               Bases.Append (Base.Value);
            end;
         end loop;
         for I in 1 .. Count loop
            declare
               X    : Uncertain (I);
               Used : Natural := 0;
            begin
               for J in 1 .. I loop
                  if Lower (I, J) /= 0.0 then
                     Used := Used + 1;
                     X.Ids (Used) := Bases (J - 1).Ids (1);
                     X.Derivatives (Used) := Lower (I, J);
                     X.Std_Devs (Used) := 1.0;
                  end if;
               end loop;
               Values.Append
                 (Uncertain'
                    (Used,
                     Means (Means'First + I - 1),
                     X.Ids (1 .. Used),
                     X.Derivatives (1 .. Used),
                     X.Std_Devs (1 .. Used)));
            end;
         end loop;
         return (True, Dimension_Mismatch, Values);
      end;
   end Correlated_Values;
end Ricemath_Uncertain.Numbers;
