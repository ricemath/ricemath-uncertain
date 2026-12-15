with Ricemath_Uncertain.Float_Helpers;
--  Native floating-point derivatives cannot be proved in SPARK.

package body Ricemath_Uncertain.Math
  with SPARK_Mode => Off
is
   package H is new Ricemath_Uncertain.Float_Helpers (Real);
   Ln_2  : constant Real := Real (Long_Float'(0.69314718055994530942));
   Ln_10 : constant Real := Real (Long_Float'(2.30258509299404568402));
   function Defined (Condition : Boolean; Derivative : Real) return Real;
   function Defined (Condition : Boolean; Derivative : Real) return Real
   is (if Condition then Derivative else H.NaN);
   function D_Exp (X : Real) return Evaluation
   is ((H.Exp (X), H.Exp (X), 0.0));
   function D_Exp2 (X : Real) return Evaluation
   is ((H.Exp2 (X), H.Exp2 (X) * Ln_2, 0.0));
   function D_Exp_M1 (X : Real) return Evaluation
   is ((H.Exp_M1 (X), H.Exp (X), 0.0));
   function D_Ln (X : Real) return Evaluation
   is ((H.Ln (X), Defined (X > 0.0, 1.0 / X), 0.0));
   function D_Ln_1p (X : Real) return Evaluation
   is ((H.Ln_1p (X), Defined (X > -1.0, 1.0 / (1.0 + X)), 0.0));
   function D_Log10 (X : Real) return Evaluation
   is ((H.Log10 (X), Defined (X > 0.0, (1.0 / X) / Ln_10), 0.0));
   function D_Log2 (X : Real) return Evaluation
   is ((H.Log2 (X), Defined (X > 0.0, (1.0 / X) / Ln_2), 0.0));
   function D_Sin (X : Real) return Evaluation
   is ((H.Sin (X), H.Cos (X), 0.0));
   function D_Cos (X : Real) return Evaluation
   is ((H.Cos (X), -H.Sin (X), 0.0));
   function D_Tan (X : Real) return Evaluation
   is ((H.Tan (X), 1.0 / H.Cos (X) / H.Cos (X), 0.0));
   function D_Asin (X : Real) return Evaluation
   is ((H.Asin (X),
        Defined (abs X < 1.0, 1.0 / H.Sqrt ((1.0 - X) * (1.0 + X))),
        0.0));
   function D_Acos (X : Real) return Evaluation
   is ((H.Acos (X), -D_Asin (X).Left, 0.0));
   function D_Sinh (X : Real) return Evaluation
   is ((H.Sinh (X), H.Cosh (X), 0.0));
   function D_Cosh (X : Real) return Evaluation
   is ((H.Cosh (X), H.Sinh (X), 0.0));
   function D_Asinh (X : Real) return Evaluation
   is ((H.Asinh (X), 1.0 / H.Hypot (X, 1.0), 0.0));
   function D_Acosh (X : Real) return Evaluation
   is ((H.Acosh (X),
        Defined (X > 1.0, (1.0 / H.Sqrt (X - 1.0)) / H.Sqrt (X + 1.0)),
        0.0));
   function D_Atanh (X : Real) return Evaluation
   is ((H.Atanh (X),
        Defined (abs X < 1.0, (1.0 / (1.0 - X)) / (1.0 + X)),
        0.0));
   function D_Abs (X : Real) return Evaluation
   is ((abs X, Defined (X /= 0.0, (if X > 0.0 then 1.0 else -1.0)), 0.0));
   function D_Erf (X : Real) return Evaluation
   is ((H.Erf (X), 2.0 / H.Sqrt (H.Pi) * H.Exp (-X * X), 0.0));
   function D_Erfc (X : Real) return Evaluation
   is ((H.Erfc (X), -D_Erf (X).Left, 0.0));
   function D_Sqrt (X : Real) return Evaluation is
      Y : constant Real := H.Sqrt (X);
   begin
      return (Y, Defined (X > 0.0, 0.5 / Y), 0.0);
   end D_Sqrt;
   function D_Cbrt (X : Real) return Evaluation is
      Y : constant Real := H.Cbrt (X);
   begin
      return (Y, Defined (X /= 0.0, (1.0 / Y) / Y / 3.0), 0.0);
   end D_Cbrt;
   function D_Log (X, Base : Real) return Evaluation is
      B : constant Real := H.Ln (Base);
   begin
      return
        (H.Ln (X) / B,
         Defined
           (X > 0.0 and then Base > 0.0 and then Base /= 1.0, (1.0 / X) / B),
         0.0);
   end D_Log;
   function D_Powf (X, P : Real) return Evaluation is
      D : Real;
   begin
      if P = 0.0 then
         D := 0.0;
      elsif P = 1.0 then
         D := 1.0;
      else
         D := Defined (X /= 0.0 or else P > 1.0, P * H.Pow (X, P - 1.0));
      end if;
      return (H.Pow (X, P), D, 0.0);
   end D_Powf;
   function D_Powi (X : Real; P : Interfaces.Integer_32) return Evaluation is
   begin
      return D_Powf (X, Real (Long_Float (P)));
   end D_Powi;
   function D_Pow (X, P : Real) return Evaluation is
      Result : Evaluation := D_Powf (X, P);
   begin
      Result.Right := Defined (X > 0.0, Result.Nominal * H.Ln (X));
      return Result;
   end D_Pow;
   function D_Atan (X : Real) return Evaluation is
      V : constant Real := H.Hypot (1.0, X);
   begin
      return (H.Atan (X), (1.0 / V) / V, 0.0);
   end D_Atan;
   function D_Atan2 (Y, X : Real) return Evaluation is
      V     : constant Real := H.Hypot (X, Y);
      Valid : constant Boolean :=
        V /= 0.0 and then not (Y = 0.0 and then X < 0.0);
   begin
      return
        (H.Atan2 (Y, X),
         Defined (Valid, (X / V) / V),
         Defined (Valid, -(Y / V) / V));
   end D_Atan2;
   function D_Tanh (X : Real) return Evaluation is
      E : constant Real := H.Exp (-2.0 * abs X);
   begin
      return (H.Tanh (X), 4.0 * E / ((1.0 + E) * (1.0 + E)), 0.0);
   end D_Tanh;
   function D_Hypot (X, Y : Real) return Evaluation is
      V : constant Real := H.Hypot (X, Y);
   begin
      return (V, Defined (V /= 0.0, X / V), Defined (V /= 0.0, Y / V));
   end D_Hypot;
   function D_Gamma (X : Real) return Evaluation is
      Y : constant Real := H.Tgamma (X);
      D : constant Real := H.Exp (H.Lgamma (X)) * Digamma (X);
   begin
      return (Y, (if H.Copy_Sign (1.0, Y) < 0.0 then -D else D), 0.0);
   end D_Gamma;
   function Digamma (X : Real) return Real is
      V                                 : Real := X;
      Correction, Z, Series, Reflection : Real := 0.0;
      D                                 : Real :=
        X - Real (Long_Float'(1.461_632_144_968_362_2));
      type Coefficients is array (Positive range <>) of Real;
      Root                              : constant Coefficients :=
        [Real (Long_Float'(0.967_672_245_447_621_2)),
         Real (Long_Float'(-0.442_763_168_983_592_1)),
         Real (Long_Float'(0.258_499_760_955_651)),
         Real (Long_Float'(-0.163_942_705_442_406_52)),
         Real (Long_Float'(0.107_824_050_691_262_37)),
         Real (Long_Float'(-0.072_199_561_256_454_71)),
         Real (Long_Float'(0.048_804_288_164_143_11)),
         Real (Long_Float'(-0.033_161_126_474_847_36)),
         Real (Long_Float'(0.022_597_648_232_218_104)),
         Real (Long_Float'(-0.015_424_765_904_948_96)),
         Real (Long_Float'(0.010_538_791_616_612_175)),
         Real (Long_Float'(-0.007_204_534_386_356_869)),
         Real (Long_Float'(0.004_926_781_395_729_853)),
         Real (Long_Float'(-0.003_369_801_655_439_328)),
         Real (Long_Float'(0.002_305_126_326_734_928)),
         Real (Long_Float'(-0.001_576_936_771_430_197_2))];
      B                                 : constant Coefficients :=
        [Real (Long_Float'(1.0 / 12.0)),
         Real (Long_Float'(1.0 / 120.0)),
         Real (Long_Float'(1.0 / 252.0)),
         Real (Long_Float'(1.0 / 240.0)),
         Real (Long_Float'(1.0 / 132.0)),
         Real (Long_Float'(691.0 / 32760.0)),
         Real (Long_Float'(1.0 / 12.0)),
         Real (Long_Float'(3617.0 / 8160.0))];
   begin
      if H.Is_NaN (X)
        or else X = -H.Infinity
        or else (X <= 0.0 and then X = H.Floor (X))
      then
         return H.NaN;
      end if;
      if X < -32.0 then
         Z := X - H.Round (X);
         Reflection := H.Pi * H.Cos (H.Pi * Z) / H.Sin (H.Pi * Z);
         V := 1.0 - X;
      elsif H.Epsilon < Real (Long_Float'(1.0e-10)) and then abs D < 0.0625
      then
         D := D - Real (Long_Float'(9.549_995_429_965_697e-17));
         for I in reverse Root'Range loop
            Series := Series * D + Root (I);
         end loop;
         return Series * D;
      end if;
      while V < 16.0 loop
         Correction := Correction - 1.0 / V;
         V := V + 1.0;
      end loop;
      Z := 1.0 / V / V;
      Series := B (B'Last);
      for I in reverse B'First .. B'Last - 1 loop
         Series := B (I) - Z * Series;
      end loop;
      return (Correction + H.Ln (V) - 0.5 / V - Z * Series) - Reflection;
   end Digamma;
   function Box_Muller (U1, U2 : Real) return Real_Pair is
      R : constant Real := H.Sqrt (-2.0 * H.Ln (U1));
      T : constant Real := 2.0 * H.Pi * U2;
   begin
      return (R * H.Cos (T), R * H.Sin (T));
   end Box_Muller;
end Ricemath_Uncertain.Math;
