package body Ricemath_Uncertain.Float_Math
  with SPARK_Mode => Off
is
   use Elementary;

   Zero : constant Real := 0.0;
   --  A variable, so the compiler does not fold the overflow away.
   Two  : Real := 2.0
   with Volatile;

   function Infinity return Real
   is (Real'Last * Two);
   function Quiet_Nan return Real
   is (Infinity - Infinity);

   function Of_Long (Value : Long_Float) return Real is
   begin
      return Real (Value);
   end Of_Long;

   function Is_Nan (X : Real) return Boolean is
   begin
      return not (X = X);
   end Is_Nan;

   function Fabs (X : Real) return Real is
   begin
      return abs X;
   end Fabs;

   function Fmax (X, Y : Real) return Real is
   begin
      if Is_Nan (X) then
         return Y;
      elsif Is_Nan (Y) then
         return X;
      end if;
      return Real'Max (X, Y);
   end Fmax;

   function Copysign (X, Y : Real) return Real is
   begin
      return Real'Copy_Sign (abs X, Y);
   end Copysign;

   function Floor (X : Real) return Real is
   begin
      return Real'Floor (X);
   end Floor;

   --  Rust rounds halves away from zero.
   function Round (X : Real) return Real is
   begin
      return Real'Rounding (X);
   end Round;

   function Exp (X : Real) return Real is
   begin
      return Elementary.Exp (X);
   end Exp;

   function Exp2 (X : Real) return Real is
   begin
      return Real (2.0)**X;
   end Exp2;

   --  Small inputs use a series, so exp (x) - 1 does not cancel.
   function Exp_M1 (X : Real) return Real is
   begin
      if abs X < 1.0E-5 then
         return X + X * X / 2.0 + X * X * X / 6.0;
      end if;
      return Elementary.Exp (X) - 1.0;
   end Exp_M1;

   function Ln (X : Real) return Real is
   begin
      if X = Zero then
         return -Infinity;
      elsif X < Zero then
         return Quiet_Nan;
      end if;
      return Log (X);
   end Ln;

   --  Correct the rounding of 1 + x (Kahan's form).
   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      elsif U - 1.0 = Zero then
         return Ln (U);
      end if;
      return Ln (U) * X / (U - 1.0);
   end Ln_1p;

   function Log10 (X : Real) return Real is
   begin
      return Log (X, 10.0);
   end Log10;

   function Log2 (X : Real) return Real is
   begin
      return Log (X, 2.0);
   end Log2;

   function Sqrt (X : Real) return Real is
   begin
      return Elementary.Sqrt (X);
   end Sqrt;

   function Cbrt (X : Real) return Real is
      R : Real;
   begin
      if X = Zero then
         return X;
      end if;
      R := Real'Copy_Sign (Exp (Log (abs X) / 3.0), X);
      return R - (R * R * R - X) / (3.0 * R * R);
   end Cbrt;

   function Pow (X, Y : Real) return Real is
   begin
      if Y = Zero then
         return 1.0;
      end if;
      return X**Y;
   end Pow;

   function Hypot (X, Y : Real) return Real is
      A     : constant Real := abs X;
      B     : constant Real := abs Y;
      Big   : constant Real := Real'Max (A, B);
      Small : constant Real := Real'Min (A, B);
   begin
      if Big = Zero then
         return Zero;
      end if;
      return Big * Elementary.Sqrt (1.0 + (Small / Big)**2);
   end Hypot;

   function Sin (X : Real) return Real is
   begin
      return Elementary.Sin (X);
   end Sin;

   function Cos (X : Real) return Real is
   begin
      return Elementary.Cos (X);
   end Cos;

   function Tan (X : Real) return Real is
   begin
      return Elementary.Tan (X);
   end Tan;

   function Asin (X : Real) return Real is
   begin
      return Elementary.Arcsin (X);
   end Asin;

   function Acos (X : Real) return Real is
   begin
      return Elementary.Arccos (X);
   end Acos;

   function Atan (X : Real) return Real is
   begin
      return Elementary.Arctan (X);
   end Atan;

   function Atan2 (Y, X : Real) return Real is
   begin
      return Elementary.Arctan (Y, X);
   end Atan2;

   function Sinh (X : Real) return Real is
   begin
      return Elementary.Sinh (X);
   end Sinh;

   function Cosh (X : Real) return Real is
   begin
      return Elementary.Cosh (X);
   end Cosh;

   function Tanh (X : Real) return Real is
   begin
      return Elementary.Tanh (X);
   end Tanh;

   function Asinh (X : Real) return Real is
   begin
      return Elementary.Arcsinh (X);
   end Asinh;

   function Acosh (X : Real) return Real is
   begin
      return Elementary.Arccosh (X);
   end Acosh;

   function Atanh (X : Real) return Real is
   begin
      return Elementary.Arctanh (X);
   end Atanh;
end Ricemath_Uncertain.Float_Math;
