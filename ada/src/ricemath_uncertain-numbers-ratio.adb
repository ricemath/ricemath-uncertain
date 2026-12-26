--  Native floating-point arithmetic cannot be proved in SPARK.

package body Ricemath_Uncertain.Numbers.Ratio
  with SPARK_Mode => Off
is
   function Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Fail (E : Ratio_Error) return Ratio_Result
   is (Success => False, Error => E);

   function Check
     (A, U_A, B, U_B, Correlation, K : Real; Error : out Ratio_Error)
      return Boolean;
   function Check
     (A, U_A, B, U_B, Correlation, K : Real; Error : out Ratio_Error)
      return Boolean is
   begin
      Error := Non_Finite;
      if not (Finite (A)
              and then Finite (U_A)
              and then Finite (B)
              and then Finite (U_B)
              and then Finite (Correlation)
              and then Finite (K))
      then
         return False;
      elsif U_A < 0.0 or else U_B < 0.0 then
         Error := Negative_Std_Dev;
      elsif Correlation < -1.0 or else Correlation > 1.0 then
         Error := Invalid_Correlation;
      elsif K <= 0.0 then
         Error := Invalid_Factor;
      elsif B = 0.0 and then U_B = 0.0 then
         Error := Zero_Denominator;
      else
         return True;
      end if;
      return False;
   end Check;

   function Max (X, Y : Real) return Real
   is (if X > Y then X else Y);

   --  The quadratic A r**2 - 2 B r + C = 0 of the scaled problem, with the
   --  discriminant D; Rho scales the roots back.
   function Solve
     (Qa, Qb, Qc, D, K, Rho : Real) return Ratio_Interval;
   function Solve
     (Qa, Qb, Qc, D, K, Rho : Real) return Ratio_Interval
   is
      function Back (R : Real) return Real
      is (if R = 0.0 then 0.0 else R * Rho);
      Root : constant Real := (if D > 0.0 then Scalar.Sqrt (D) else 0.0);
      Sign : constant Real := (if Qb < 0.0 then -1.0 else 1.0);
      T    : constant Real := Qb + Sign * K * Root;
      R1   : constant Real := Back (T / Qa);
      R2   : constant Real := (if T /= 0.0 then Back (Qc / T) else 0.0);
      Lo   : constant Real := (if R1 > R2 then R2 else R1);
      Hi   : constant Real := (if R1 > R2 then R1 else R2);
   begin
      if Qa = 0.0 then
         if Qb = 0.0 then
            return (Kind => Unlimited);
         elsif Qb > 0.0 then
            return (Kind => At_Least, Only_At_Least => Back (Qc / (Qb + Qb)));
         else
            return (Kind => At_Most, Only_At_Most => Back (Qc / (Qb + Qb)));
         end if;
      elsif Qa < 0.0 and then D <= 0.0 then
         return (Kind => Unlimited);
      elsif Qa > 0.0 then
         return (Kind => Bounded, Lower => Lo, Upper => Hi);
      else
         return
           (Kind => Outside, Outside_At_Most => Lo, Outside_At_Least => Hi);
      end if;
   end Solve;

   function Ratio_Interval_Call
     (A, U_A, B, U_B, Correlation, K : Real) return Ratio_Result
   is
      Error : Ratio_Error;
   begin
      if not Check (A, U_A, B, U_B, Correlation, K, Error) then
         return Fail (Error);
      end if;
      declare
         --  Scale both sides to about 1 so that no product overflows.
         Sa : constant Real :=
           (if Max (abs A, U_A) = 0.0 then 1.0 else Max (abs A, U_A));
         Sb : constant Real := Max (abs B, U_B);
         A1 : constant Real := A / Sa;
         Ua : constant Real := U_A / Sa;
         B1 : constant Real := B / Sb;
         Ub : constant Real := U_B / Sb;
         K2 : constant Real := K * K;
         Qa : constant Real := (B1 - K * Ub) * (B1 + K * Ub);
         Qc : constant Real := (A1 - K * Ua) * (A1 + K * Ua);
         Qb : constant Real := A1 * B1 - K2 * Correlation * Ua * Ub;
         P  : constant Real := B1 * Ua;
         Q  : constant Real := A1 * Ub;
         M  : constant Real := P - Correlation * Q;
         G  : constant Real := (1.0 - Correlation) * (1.0 + Correlation);
         S  : constant Real := M * M + G * Q * Q;
         W  : constant Real := G * Ua * Ua * Ub * Ub;
         D  : constant Real := S - K2 * W;
      begin
         return
           (Success => True, Value => Solve (Qa, Qb, Qc, D, K, Sa / Sb));
      end;
   end Ratio_Interval_Call;

   function Ratio_Interval_Of
     (A, B : Uncertain; K : Real) return Ratio_Result
   is
      Ua   : constant Real := Std_Dev (A);
      Ub   : constant Real := Std_Dev (B);
      Corr : Real := 0.0;
   begin
      if Ua > 0.0 and then Ub > 0.0 then
         Corr := Covariance (A, B) / Ua / Ub;
         if Corr > 1.0 then
            Corr := 1.0;
         elsif Corr < -1.0 then
            Corr := -1.0;
         end if;
      end if;
      return Ratio_Interval_Call (A.Nominal, Ua, B.Nominal, Ub, Corr, K);
   end Ratio_Interval_Of;
end Ricemath_Uncertain.Numbers.Ratio;
