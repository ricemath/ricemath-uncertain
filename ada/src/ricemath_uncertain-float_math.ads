with Ada.Numerics.Generic_Elementary_Functions;

--  Float helpers of the Rust Float trait. Math runs in the Ada standard
--  elementary functions, so last bits can differ from Rust.
generic
   type Real is digits <>;
package Ricemath_Uncertain.Float_Math
  with SPARK_Mode => Off
is
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Epsilon : constant Real := Real'Epsilon;

   function Of_Long (Value : Long_Float) return Real;
   function Is_Nan (X : Real) return Boolean;
   function Fabs (X : Real) return Real;
   function Fmax (X, Y : Real) return Real;
   function Copysign (X, Y : Real) return Real;
   function Floor (X : Real) return Real;
   function Round (X : Real) return Real;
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
   function Hypot (X, Y : Real) return Real;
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
end Ricemath_Uncertain.Float_Math;
