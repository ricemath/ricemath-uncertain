with Interfaces;
with Ricemath_Uncertain.Float_Helpers;
--  Native floating-point derivatives cannot be proved in SPARK.

generic
   type Real is digits <>;
package Ricemath_Uncertain.Math with SPARK_Mode => Off is
   package H is new Ricemath_Uncertain.Float_Helpers (Real);
   Ln_2  : constant Real := H.Of_64 (0.69314718055994530942);
   Ln_10 : constant Real := H.Of_64 (2.30258509299404568402);
   --  Keep a derivative in its input units; return NaN if undefined.
   function Defined (Condition : Boolean; Derivative : Real) return Real
   is (if Condition then Derivative else H.NaN);
   --  Left and Right are partials with respect to the argument order.
   --  All inputs are dimensionless, except angles in radians and the
   --  matching units of sqrt, cbrt, powers, abs and hypot.
   --  Domain errors are IEEE NaN, not exceptions or Error records.
   type Evaluation is record
      Nominal, Left, Right : Real := 0.0;
   end record;
   --  exp(x); slope exp(x). No domain error.
   function D_Exp (X : Real) return Evaluation
   is ((H.Exp (X), H.Exp (X), 0.0));
   --  2**x; slope 2**x ln(2). No domain error.
   function D_Exp2 (X : Real) return Evaluation
   is ((H.Exp2 (X), H.Exp2 (X) * Ln_2, 0.0));
   --  exp(x)-1; slope exp(x). No domain error.
   function D_Exp_M1 (X : Real) return Evaluation
   is ((H.Exp_M1 (X), H.Exp (X), 0.0));
   --  ln(x); slope 1/x. Undefined slope for x <= 0.
   function D_Ln (X : Real) return Evaluation
   is ((H.Ln (X), Defined (X > 0.0, 1.0 / X), 0.0));
   --  ln(1+x); slope 1/(1+x). Undefined for x <= -1.
   function D_Ln_1p (X : Real) return Evaluation
   is ((H.Ln_1p (X), Defined (X > -1.0, 1.0 / (1.0 + X)), 0.0));
   --  log10(x); slope (1/x)/ln(10). Undefined for x <= 0.
   function D_Log10 (X : Real) return Evaluation
   is ((H.Log10 (X), Defined (X > 0.0, (1.0 / X) / Ln_10), 0.0));
   --  log2(x); slope (1/x)/ln(2). Undefined for x <= 0.
   function D_Log2 (X : Real) return Evaluation
   is ((H.Log2 (X), Defined (X > 0.0, (1.0 / X) / Ln_2), 0.0));
   --  sin(x), radians; slope cos(x). No domain error.
   function D_Sin (X : Real) return Evaluation
   is ((H.Sin (X), H.Cos (X), 0.0));
   --  cos(x), radians; slope -sin(x). No domain error.
   function D_Cos (X : Real) return Evaluation
   is ((H.Cos (X), -H.Sin (X), 0.0));
   --  tan(x), radians; slope 1/cos(x)/cos(x). Poles yield IEEE limits.
   function D_Tan (X : Real) return Evaluation
   is ((H.Tan (X), 1.0 / H.Cos (X) / H.Cos (X), 0.0));
   --  asin(x), radians; slope 1/sqrt((1-x)(1+x)). Undefined at |x| >= 1.
   function D_Asin (X : Real) return Evaluation
   is ((H.Asin (X),
        Defined (abs X < 1.0, 1.0 / H.Sqrt ((1.0 - X) * (1.0 + X))),
        0.0));
   --  acos(x), radians; slope -asin slope. Undefined at |x| >= 1.
   function D_Acos (X : Real) return Evaluation
   is ((H.Acos (X), -D_Asin (X).Left, 0.0));
   --  sinh(x); slope cosh(x). No domain error.
   function D_Sinh (X : Real) return Evaluation
   is ((H.Sinh (X), H.Cosh (X), 0.0));
   --  cosh(x); slope sinh(x). No domain error.
   function D_Cosh (X : Real) return Evaluation
   is ((H.Cosh (X), H.Sinh (X), 0.0));
   --  asinh(x); slope 1/hypot(x,1). No domain error.
   function D_Asinh (X : Real) return Evaluation
   is ((H.Asinh (X), 1.0 / H.Hypot (X, 1.0), 0.0));
   --  acosh(x); slope (1/sqrt(x-1))/sqrt(x+1). Undefined at x <= 1.
   function D_Acosh (X : Real) return Evaluation
   is ((H.Acosh (X),
        Defined (X > 1.0, (1.0 / H.Sqrt (X - 1.0)) / H.Sqrt (X + 1.0)),
        0.0));
   --  atanh(x); slope (1/(1-x))/(1+x). Undefined at |x| >= 1.
   function D_Atanh (X : Real) return Evaluation
   is ((H.Atanh (X),
        Defined (abs X < 1.0, (1.0 / (1.0 - X)) / (1.0 + X)),
        0.0));
   --  |x|, input units; slope sign(x). Undefined at zero.
   function D_Abs (X : Real) return Evaluation
   is ((abs X, Defined (X /= 0.0, (if X > 0.0 then 1.0 else -1.0)), 0.0));
   --  erf(x); slope 2/sqrt(pi) exp(-x*x). No domain error.
   function D_Erf (X : Real) return Evaluation
   is ((H.Erf (X), 2.0 / H.Sqrt (H.Pi) * H.Exp (-X * X), 0.0));
   --  erfc(x); slope -erf slope. No domain error.
   function D_Erfc (X : Real) return Evaluation
   is ((H.Erfc (X), -D_Erf (X).Left, 0.0));
   --  sqrt(x), square-root units; slope 0.5/sqrt(x). Undefined at x <= 0.
   function D_Sqrt (X : Real) return Evaluation
   is ((H.Sqrt (X), Defined (X > 0.0, 0.5 / H.Sqrt (X)), 0.0));
   --  cbrt(x), cube-root units; slope (1/y)/y/3. Undefined at zero.
   function D_Cbrt (X : Real) return Evaluation
   is ((H.Cbrt (X),
        Defined (X /= 0.0, (1.0 / H.Cbrt (X)) / H.Cbrt (X) / 3.0),
        0.0));
   --  ln(x)/ln(base); slope (1/x)/ln(base). Requires x, base > 0, base /= 1.
   function D_Log (X, Base : Real) return Evaluation
   is ((H.Ln (X) / H.Ln (Base),
        Defined
          (X > 0.0 and then Base > 0.0 and then Base /= 1.0,
           (1.0 / X) / H.Ln (Base)),
        0.0));
   --  x**p, power units; slope p*x**(p-1). Zero base needs p >= 1 or p = 0.
   function D_Powf (X, P : Real) return Evaluation
   is ((H.Pow (X, P),
        (if P = 0.0
         then 0.0
         elsif P = 1.0
         then 1.0
         else Defined (X /= 0.0 or else P > 1.0, P * H.Pow (X, P - 1.0))),
        0.0));
   --  x**p; slope powf with a rounded i32 exponent. Same units and errors.
   function D_Powi (X : Real; P : Interfaces.Integer_32) return Evaluation
   is (D_Powf (X, H.Of_64 (Long_Float (P))));
   --  x**p; partials p*x**(p-1), y*ln(x). Exponent slope requires x > 0.
   function D_Pow (X, P : Real) return Evaluation;
   --  atan(x), radians; slope (1/hypot(1,x))/hypot(1,x). No domain error.
   function D_Atan (X : Real) return Evaluation
   is ((H.Atan (X), (1.0 / H.Hypot (1.0, X)) / H.Hypot (1.0, X), 0.0));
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
