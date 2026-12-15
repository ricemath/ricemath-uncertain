with Ada.Containers.Indefinite_Vectors;
with Ricemath_Uncertain.Float_Helpers;
with Ricemath_Uncertain.Math;
--  Floating-point storage and later arithmetic use native real types.

generic
   type Real is digits <>;
package Ricemath_Uncertain.Numbers with SPARK_Mode => Off is
   package Scalar is new Ricemath_Uncertain.Float_Helpers (Real);
   package Math is new Ricemath_Uncertain.Math (Real);

   Version     : constant String := Ricemath_Uncertain.Version;
   Batch_Chunk : constant Positive := Ricemath_Uncertain.Batch_Chunk;

   type Real_Array is array (Natural range <>) of Real;
   type Id_Array is array (Natural range <>) of Var_Id;
   type Uncertain (Input_Count : Natural) is record
      Nominal     : Real := 0.0;
      Ids         : Id_Array (1 .. Input_Count);
      Derivatives : Real_Array (1 .. Input_Count) := [others => 0.0];
      Std_Devs    : Real_Array (1 .. Input_Count) := [others => 0.0];
   end record;
   subtype Uncertain_N is Uncertain;

   type Mc_Result is record
      Samples                  : Natural := 0;
      Mean, Std_Dev, Low, High : Real := 0.0;
   end record;
   --  Exact(x) has no inputs. New_Input has slope 1 in input units.
   --  New_Input rejects NaN or negative sigma before identity exhaustion.
   type Input_Result
     (Success : Boolean := False;
      Kind    : Error_Kind := Invalid_Std_Dev)
   is record
      case Success is
         when True =>
            Value : Uncertain (1);

         when False =>
            Failure : Error (Kind, 0);
      end case;
   end record;
   function New_Input (Value, Sigma : Real) return Input_Result;
   --  Constant value in its own units, with zero uncertainty; no errors.
   function Exact (Value : Real) return Uncertain;
   --  Nominal is the central value in output units; no errors.
   function Nominal (X : Uncertain) return Real;
   --  Derivatives are sorted by identity, in output/input units; no errors.
   type Derivative is record
      Id    : Var_Id;
      Slope : Real;
   end record;
   type Derivative_Array is array (Natural range <>) of Derivative;
   function Derivatives (X : Uncertain) return Derivative_Array;
   --  sqrt(sum((slope*sigma)**2)), output units; undefined slopes give NaN.
   function Std_Dev (X : Uncertain) return Real;
   --  sum(shared slope*sigma products), product units; NaN propagates.
   function Covariance (A, B : Uncertain) return Real;
   --  Covariance(X,X), squared output units; NaN propagates.
   function Variance (X : Uncertain) return Real;
   --  Covariance/(sigma_a*sigma_b), unitless; zero sigma gives NaN.
   function Correlation (A, B : Uncertain) return Real;
   --  Arithmetic applies the chain rule. Units follow each operation.
   --  Division by zero uses IEEE limits; undefined slopes give NaN.
   function "+" (A, B : Uncertain) return Uncertain;
   function "-" (A, B : Uncertain) return Uncertain;
   function "*" (A, B : Uncertain) return Uncertain;
   function "/" (A, B : Uncertain) return Uncertain;
   function "-" (X : Uncertain) return Uncertain;
   function "+" (A : Uncertain; B : Real) return Uncertain
   is (A + Exact (B));
   function "+" (A : Real; B : Uncertain) return Uncertain
   is (Exact (A) + B);
   function "-" (A : Uncertain; B : Real) return Uncertain
   is (A - Exact (B));
   function "-" (A : Real; B : Uncertain) return Uncertain
   is (Exact (A) - B);
   function "*" (A : Uncertain; B : Real) return Uncertain
   is (A * Exact (B));
   function "*" (A : Real; B : Uncertain) return Uncertain
   is (Exact (A) * B);
   function "/" (A : Uncertain; B : Real) return Uncertain
   is (A / Exact (B));
   function "/" (A : Real; B : Uncertain) return Uncertain
   is (Exact (A) / B);
   type Unary_Operation is
     (Exp,
      Exp2,
      Exp_M1,
      Ln,
      Ln_1p,
      Log10,
      Log2,
      Sqrt,
      Cbrt,
      Sin,
      Cos,
      Tan,
      Asin,
      Acos,
      Atan,
      Sinh,
      Cosh,
      Tanh,
      Asinh,
      Acosh,
      Atanh,
      Absolute,
      Erf,
      Erfc,
      Gamma,
      Negate);
   --  Apply uses the selected Math.D_* formula and its domain and units.
   --  Undefined derivatives give NaN, including at zero sigma.
   function Apply (Op : Unary_Operation; X : Uncertain) return Uncertain;
   --  Transcendental inputs and outputs are dimensionless unless stated.
   --  Each undefined real slope gives NaN uncertainty, without an exception.
   --  exp(x); slope exp(x). No domain error.
   function Exp (X : Uncertain) return Uncertain
   is (Apply (Exp, X));
   --  2**x; slope 2**x ln(2). No domain error.
   function Exp2 (X : Uncertain) return Uncertain
   is (Apply (Exp2, X));
   --  exp(x)-1; slope exp(x). No domain error.
   function Exp_M1 (X : Uncertain) return Uncertain
   is (Apply (Exp_M1, X));
   --  ln(x); slope 1/x. Undefined slope for x <= 0.
   function Ln (X : Uncertain) return Uncertain
   is (Apply (Ln, X));
   --  ln(1+x); slope 1/(1+x). Undefined for x <= -1.
   function Ln_1p (X : Uncertain) return Uncertain
   is (Apply (Ln_1p, X));
   --  log10(x); slope (1/x)/ln(10). Undefined for x <= 0.
   function Log10 (X : Uncertain) return Uncertain
   is (Apply (Log10, X));
   --  log2(x); slope (1/x)/ln(2). Undefined for x <= 0.
   function Log2 (X : Uncertain) return Uncertain
   is (Apply (Log2, X));
   --  sqrt(x), square-root units; slope 0.5/sqrt(x). Undefined at x <= 0.
   function Sqrt (X : Uncertain) return Uncertain
   is (Apply (Sqrt, X));
   --  cbrt(x), cube-root units; slope (1/y)/y/3. Undefined at zero.
   function Cbrt (X : Uncertain) return Uncertain
   is (Apply (Cbrt, X));
   --  sin(x), radians; slope cos(x). No domain error.
   function Sin (X : Uncertain) return Uncertain
   is (Apply (Sin, X));
   --  cos(x), radians; slope -sin(x). No domain error.
   function Cos (X : Uncertain) return Uncertain
   is (Apply (Cos, X));
   --  tan(x), radians; slope 1/cos(x)/cos(x). Poles yield IEEE limits.
   function Tan (X : Uncertain) return Uncertain
   is (Apply (Tan, X));
   --  asin(x), radians; slope 1/sqrt((1-x)(1+x)). Undefined at |x| >= 1.
   function Asin (X : Uncertain) return Uncertain
   is (Apply (Asin, X));
   --  acos(x), radians; slope -asin slope. Undefined at |x| >= 1.
   function Acos (X : Uncertain) return Uncertain
   is (Apply (Acos, X));
   --  atan(x), radians; slope (1/hypot(1,x))/hypot(1,x). No domain error.
   function Atan (X : Uncertain) return Uncertain
   is (Apply (Atan, X));
   --  sinh(x); slope cosh(x). No domain error.
   function Sinh (X : Uncertain) return Uncertain
   is (Apply (Sinh, X));
   --  cosh(x); slope sinh(x). No domain error.
   function Cosh (X : Uncertain) return Uncertain
   is (Apply (Cosh, X));
   --  tanh(x); slope 4e/(1+e)**2, e=exp(-2|x|). No domain error.
   function Tanh (X : Uncertain) return Uncertain
   is (Apply (Tanh, X));
   --  asinh(x); slope 1/hypot(x,1). No domain error.
   function Asinh (X : Uncertain) return Uncertain
   is (Apply (Asinh, X));
   --  acosh(x); slope (1/sqrt(x-1))/sqrt(x+1). Undefined at x <= 1.
   function Acosh (X : Uncertain) return Uncertain
   is (Apply (Acosh, X));
   --  atanh(x); slope (1/(1-x))/(1+x). Undefined at |x| >= 1.
   function Atanh (X : Uncertain) return Uncertain
   is (Apply (Atanh, X));
   --  |x|, input units; slope sign(x). Undefined at zero.
   function Absolute (X : Uncertain) return Uncertain
   is (Apply (Absolute, X));
   --  erf(x); slope 2/sqrt(pi) exp(-x*x). No domain error.
   function Erf (X : Uncertain) return Uncertain
   is (Apply (Erf, X));
   --  erfc(x); slope -erf slope. No domain error.
   function Erfc (X : Uncertain) return Uncertain
   is (Apply (Erfc, X));
   --  gamma(x); slope signed exp(lgamma(x))*psi(x). Undefined at poles.
   function Gamma (X : Uncertain) return Uncertain
   is (Apply (Gamma, X));
   --  x**p; units raised to p; undefined real slopes give NaN.
   function Powf (X : Uncertain; P : Real) return Uncertain;
   --  Integer x**p, units raised to p; undefined real slopes give NaN.
   function Powi (X : Uncertain; P : Integer) return Uncertain
   is (Powf (X, Real (Long_Float (P))));
   --  x**p, units raised to p; exponent slope requires positive x.
   function Pow (X, P : Uncertain) return Uncertain;
   --  ln(x)/ln(base), unitless; invalid domain gives NaN.
   function Log (X : Uncertain; Base : Real) return Uncertain;
   --  atan2(y,x), radians; undefined on y=0,x<=0.
   function Atan2 (Y, X : Uncertain) return Uncertain;
   --  hypot(x,y), input units; undefined derivative at the origin.
   function Hypot (X, Y : Uncertain) return Uncertain;
   package Value_Vectors is new
     Ada.Containers.Indefinite_Vectors (Natural, Uncertain);
   type Matrix is array (Positive range <>, Positive range <>) of Real;
   type Values_Result
     (Success : Boolean := False;
      Kind    : Error_Kind := Dimension_Mismatch)
   is record
      case Success is
         when True =>
            Value : Value_Vectors.Vector;

         when False =>
            Failure : Error (Kind, 0);
      end case;
   end record;
   --  Matrix of pairwise covariance, product units; NaN propagates.
   function Covariance_Matrix (Values : Value_Vectors.Vector) return Matrix;
   --  Means + Cholesky(cov)*unit inputs, in input units.
   --  Errors: dimensions, nonfinite, symmetry, PSD, identity exhaustion.
   --  Matrix checks use max(1e-12, 64*epsilon)*max(abs(cov)).
   function Correlated_Values
     (Means : Real_Array; Cov : Matrix) return Values_Result;
private
   function Cholesky (Cov : Matrix; Lower : out Matrix) return Values_Result;
end Ricemath_Uncertain.Numbers;
