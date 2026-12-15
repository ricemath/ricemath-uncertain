--  Native floating-point derivatives cannot be proved in SPARK.

package body Ricemath_Uncertain.Math
  with SPARK_Mode => Off
is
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
        X - H.Of_64 (1.461_632_144_968_362_2);
      type Coefficients is array (Positive range <>) of Real;
      Root                              : constant Coefficients :=
        [H.Of_64 (0.967_672_245_447_621_2),
         H.Of_64 (-0.442_763_168_983_592_1),
         H.Of_64 (0.258_499_760_955_651),
         H.Of_64 (-0.163_942_705_442_406_52),
         H.Of_64 (0.107_824_050_691_262_37),
         H.Of_64 (-0.072_199_561_256_454_71),
         H.Of_64 (0.048_804_288_164_143_11),
         H.Of_64 (-0.033_161_126_474_847_36),
         H.Of_64 (0.022_597_648_232_218_104),
         H.Of_64 (-0.015_424_765_904_948_96),
         H.Of_64 (0.010_538_791_616_612_175),
         H.Of_64 (-0.007_204_534_386_356_869),
         H.Of_64 (0.004_926_781_395_729_853),
         H.Of_64 (-0.003_369_801_655_439_328),
         H.Of_64 (0.002_305_126_326_734_928),
         H.Of_64 (-0.001_576_936_771_430_197_2)];
      B                                 : constant Coefficients :=
        [H.Of_64 (1.0 / 12.0),
         H.Of_64 (1.0 / 120.0),
         H.Of_64 (1.0 / 252.0),
         H.Of_64 (1.0 / 240.0),
         H.Of_64 (1.0 / 132.0),
         H.Of_64 (691.0 / 32760.0),
         H.Of_64 (1.0 / 12.0),
         H.Of_64 (3617.0 / 8160.0)];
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
      elsif H.Epsilon < H.Of_64 (1.0e-10) and then abs D < 0.0625 then
         D := D - H.Of_64 (9.549_995_429_965_697e-17);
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
