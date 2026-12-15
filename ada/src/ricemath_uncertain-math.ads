with Interfaces;
--  Native floating-point derivatives cannot be proved in SPARK.

generic
   type Real is digits <>;
package Ricemath_Uncertain.Math with SPARK_Mode => Off is
   --  Left and Right are partials with respect to the argument order.
   --  All inputs are dimensionless, except angles in radians and the
   --  matching units of sqrt, cbrt, powers, abs and hypot.
   --  Domain errors are IEEE NaN, not exceptions or Error records.
   type Evaluation is record
      Nominal, Left, Right : Real := 0.0;
   end record;
   --  exp(x); slope exp(x). No domain error.
   function D_Exp (X : Real) return Evaluation;
   --  2**x; slope 2**x ln(2). No domain error.
   function D_Exp2 (X : Real) return Evaluation;
   --  exp(x)-1; slope exp(x). No domain error.
   function D_Exp_M1 (X : Real) return Evaluation;
   --  ln(x); slope 1/x. Undefined slope for x <= 0.
   function D_Ln (X : Real) return Evaluation;
   --  ln(1+x); slope 1/(1+x). Undefined for x <= -1.
   function D_Ln_1p (X : Real) return Evaluation;
   --  log10(x); slope (1/x)/ln(10). Undefined for x <= 0.
   function D_Log10 (X : Real) return Evaluation;
   --  log2(x); slope (1/x)/ln(2). Undefined for x <= 0.
   function D_Log2 (X : Real) return Evaluation;
   --  sin(x), radians; slope cos(x). No domain error.
   function D_Sin (X : Real) return Evaluation;
   --  cos(x), radians; slope -sin(x). No domain error.
   function D_Cos (X : Real) return Evaluation;
   --  tan(x), radians; slope 1/cos(x)/cos(x). Poles yield IEEE limits.
   function D_Tan (X : Real) return Evaluation;
   --  asin(x), radians; slope 1/sqrt((1-x)(1+x)). Undefined at |x| >= 1.
   function D_Asin (X : Real) return Evaluation;
   --  acos(x), radians; slope -asin slope. Undefined at |x| >= 1.
   function D_Acos (X : Real) return Evaluation;
   --  sinh(x); slope cosh(x). No domain error.
   function D_Sinh (X : Real) return Evaluation;
   --  cosh(x); slope sinh(x). No domain error.
   function D_Cosh (X : Real) return Evaluation;
   --  asinh(x); slope 1/hypot(x,1). No domain error.
   function D_Asinh (X : Real) return Evaluation;
   --  acosh(x); slope (1/sqrt(x-1))/sqrt(x+1). Undefined at x <= 1.
   function D_Acosh (X : Real) return Evaluation;
   --  atanh(x); slope (1/(1-x))/(1+x). Undefined at |x| >= 1.
   function D_Atanh (X : Real) return Evaluation;
   --  |x|, input units; slope sign(x). Undefined at zero.
   function D_Abs (X : Real) return Evaluation;
   --  erf(x); slope 2/sqrt(pi) exp(-x*x). No domain error.
   function D_Erf (X : Real) return Evaluation;
   --  erfc(x); slope -erf slope. No domain error.
   function D_Erfc (X : Real) return Evaluation;
   --  sqrt(x), square-root units; slope 0.5/sqrt(x). Undefined at x <= 0.
   function D_Sqrt (X : Real) return Evaluation;
   --  cbrt(x), cube-root units; slope (1/y)/y/3. Undefined at zero.
   function D_Cbrt (X : Real) return Evaluation;
   --  ln(x)/ln(base); slope (1/x)/ln(base). Requires x, base > 0, base /= 1.
   function D_Log (X, Base : Real) return Evaluation;
   --  x**p, power units; slope p*x**(p-1). Zero base needs p >= 1 or p = 0.
   function D_Powf (X, P : Real) return Evaluation;
   --  x**p; slope powf with a rounded i32 exponent. Same units and errors.
   function D_Powi (X : Real; P : Interfaces.Integer_32) return Evaluation;
   --  x**p; partials p*x**(p-1), y*ln(x). Exponent slope requires x > 0.
   function D_Pow (X, P : Real) return Evaluation;
   --  atan(x), radians; slope (1/hypot(1,x))/hypot(1,x). No domain error.
   function D_Atan (X : Real) return Evaluation;
   --  atan2(y,x), radians; partials (x/h)/h, -(y/h)/h.
   --  Undefined at the origin and at y = 0, x < 0.
   function D_Atan2 (Y, X : Real) return Evaluation;
   --  tanh(x); slope 4e/(1+e)**2, e=exp(-2|x|). No domain error.
   function D_Tanh (X : Real) return Evaluation;
   --  hypot(x,y), input units; partials x/h, y/h. Undefined at origin.
   function D_Hypot (X, Y : Real) return Evaluation;
   --  gamma(x); slope signed exp(lgamma(x))*psi(x). Undefined at poles.
   function D_Gamma (X : Real) return Evaluation;
   --  psi(x) = gamma'(x)/gamma(x), dimensionless. NaN at nonpositive
   --  integers, NaN and negative infinity. Uses recurrence and reflection.
   function Digamma (X : Real) return Real;
   type Real_Pair is record
      First, Second : Real;
   end record;
   --  sqrt(-2 ln(u1)) * (cos(2 pi u2), sin(2 pi u2)), standard normals.
   --  Uniform inputs must be in (0,1]. Invalid inputs use IEEE limits.
   function Box_Muller (U1, U2 : Real) return Real_Pair;
end Ricemath_Uncertain.Math;
