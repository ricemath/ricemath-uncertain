--  Native floating-point functions cannot be proved in SPARK.

generic
   type Real is digits <>;
package Ricemath_Uncertain.Float_Helpers with SPARK_Mode => Off is
   Epsilon  : constant Real := Real'Model_Epsilon;
   Pi_64    : constant Long_Float := 3.14159265358979323846;
   Pi       : constant Real := Real (Pi_64);
   Infinity : constant Real := Real'Last * Real'Value ("2.0");
   NaN      : constant Real := Infinity - Infinity;

   function Of_64 (X : Long_Float) return Real
   is (Real (X));
   function Is_NaN (X : Real) return Boolean
   is (X /= X);
   function Fabs (X : Real) return Real
   is (abs X);
   function Floor (X : Real) return Real
   is (Real'Floor (X));
   function Round (X : Real) return Real
   is (Real'Rounding (X));
   function Copy_Sign (X, Y : Real) return Real
   is (Real'Copy_Sign (X, Y));
   function Fmax (X, Y : Real) return Real;
   function Exp (X : Real) return Real;
   function Exp2 (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Ln_1p (X : Real) return Real;
   function Log10 (X : Real) return Real;
   function Log2 (X : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Cbrt (X : Real) return Real;
   function Pow (X, Y : Real) return Real;
   function Sin (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Tan (X : Real) return Real;
   function Asin (X : Real) return Real;
   function Acos (X : Real) return Real;
   function Atan (X : Real) return Real;
   function Atan2 (Y, X : Real) return Real;
   function Sinh (X : Real) return Real;
   function Cosh (X : Real) return Real;
   function Tanh (X : Real) return Real;
   function Asinh (X : Real) return Real;
   function Acosh (X : Real) return Real;
   function Atanh (X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
   --  The elementary package has no error or gamma functions.
   --  These use convergent series and a shifted Stirling expansion.
   function Erf (X : Real) return Real;
   function Erfc (X : Real) return Real;
   function Tgamma (X : Real) return Real;
   function Lgamma (X : Real) return Real;
end Ricemath_Uncertain.Float_Helpers;
