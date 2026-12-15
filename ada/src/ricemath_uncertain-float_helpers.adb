with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Uncertain.Float_Helpers
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Wide_Math is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   Ln_2  : constant Real := Real (Long_Float'(0.69314718055994530942));
   Ln_10 : constant Real := Real (Long_Float'(2.30258509299404568402));

   function Fmax (X, Y : Real) return Real
   is (if Is_NaN (X) or else Y > X then Y else X);

   --  Native overflow has the same limit for exp and hyperbolic functions.
   generic
      with function Native (X : Real) return Real;
      Signed : Boolean := False;
   function With_Overflow (X : Real) return Real;
   function With_Overflow (X : Real) return Real is
   begin
      return Native (X);
   exception
      when Constraint_Error =>
         return (if Signed then Copy_Sign (Infinity, X) else Infinity);
   end With_Overflow;
   function Native_Exp is new With_Overflow (Math.Exp);
   function Native_Sinh is new With_Overflow (Math.Sinh, Signed => True);
   function Native_Cosh is new With_Overflow (Math.Cosh);

   function Exp (X : Real) return Real
   is (if Is_NaN (X) or else X = Infinity
       then X
       elsif X = -Infinity
       then 0.0
       else Native_Exp (X));

   function Exp2 (X : Real) return Real
   is (Exp (X * Ln_2));

   function Exp_M1 (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
   begin
      if abs X > 0.5 or else Is_NaN (X) then
         return Exp (X) - 1.0;
      end if;
      for N in 2 .. 64 loop
         Term := Term * X / Real (N);
         exit when Sum + Term = Sum;
         Sum := Sum + Term;
      end loop;
      return Sum;
   end Exp_M1;

   function Ln (X : Real) return Real is
   begin
      if Is_NaN (X) or else X = Infinity then
         return X;
      elsif X < 0.0 then
         return NaN;
      elsif X = 0.0 then
         return -Infinity;
      end if;
      return Math.Log (X);
   end Ln;

   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      elsif U <= 0.0 or else abs X > 0.5 or else Is_NaN (X) then
         return Ln (U);
      end if;
      return Ln (U) * (X / (U - 1.0));
   end Ln_1p;

   function Log10 (X : Real) return Real
   is (Ln (X) / Ln_10);
   function Log2 (X : Real) return Real
   is (Ln (X) / Ln_2);

   function Sqrt (X : Real) return Real is
   begin
      if X < 0.0 then
         return NaN;
      elsif X = 0.0 or else X = Infinity or else Is_NaN (X) then
         return X;
      end if;
      return Math.Sqrt (X);
   end Sqrt;

   function Cbrt (X : Real) return Real is
      Y : Real;
   begin
      if X = 0.0 or else abs X = Infinity or else Is_NaN (X) then
         return X;
      end if;
      Y := Exp (Ln (abs X) / 3.0);
      --  Refine without forming a square that could overflow.
      Y := Y + ((abs X / Y) / Y - Y) / 3.0;
      return Copy_Sign (X => Y, Y => X);
   end Cbrt;

   function Pow (X, Y : Real) return Real is
      Result : Real;
   begin
      if Y = 0.0 or else X = 1.0 then
         return 1.0;
      elsif Is_NaN (X) or else Is_NaN (Y) then
         return NaN;
      elsif abs Y = Infinity then
         if abs X = 1.0 then
            return 1.0;
         end if;
         return (if (abs X > 1.0) = (Y > 0.0) then Infinity else 0.0);
      elsif abs X = Infinity then
         Result := (if Y > 0.0 then Infinity else 0.0);
      elsif X < 0.0 and then Floor (Y) /= Y then
         return NaN;
      elsif X = 0.0 then
         Result := (if Y > 0.0 then 0.0 else Infinity);
      else
         Result := Exp (Y * Ln (abs X));
      end if;
      if Copy_Sign (1.0, X) < 0.0
        and then abs Y < 2.0 / Epsilon
        and then Floor (Y) = Y
        and then Y - 2.0 * Floor (Y / 2.0) = 1.0
      then
         return -Result;
      end if;
      return Result;
   end Pow;

   function Sin (X : Real) return Real
   is (if Is_NaN (X) or else abs X = Infinity then NaN else Math.Sin (X));
   function Cos (X : Real) return Real
   is (if Is_NaN (X) or else abs X = Infinity then NaN else Math.Cos (X));
   function Tan (X : Real) return Real
   is (if Is_NaN (X) or else abs X = Infinity then NaN else Math.Tan (X));
   function Asin (X : Real) return Real
   is (if Is_NaN (X) or else abs X > 1.0 then NaN else Math.Arcsin (X));
   function Acos (X : Real) return Real
   is (if Is_NaN (X) or else abs X > 1.0 then NaN else Math.Arccos (X));
   function Atan (X : Real) return Real
   is (if Is_NaN (X) then NaN else Math.Arctan (X));

   function Atan2 (Y, X : Real) return Real is
   begin
      if Is_NaN (X) or else Is_NaN (Y) then
         return NaN;
      elsif Y = 0.0 then
         return Copy_Sign ((if Copy_Sign (1.0, X) < 0.0 then Pi else 0.0), Y);
      elsif abs X = Infinity and then abs Y = Infinity then
         return Copy_Sign ((if X > 0.0 then Pi / 4.0 else 3.0 * Pi / 4.0), Y);
      end if;
      return Math.Arctan (Y, X);
   end Atan2;

   function Sinh (X : Real) return Real
   is (if Is_NaN (X) or else abs X = Infinity then X else Native_Sinh (X));
   function Cosh (X : Real) return Real
   is (if Is_NaN (X)
       then X
       elsif abs X = Infinity
       then Infinity
       else Native_Cosh (X));

   function Tanh (X : Real) return Real
   is (if Is_NaN (X)
       then X
       elsif abs X = Infinity
       then Copy_Sign (1.0, X)
       else Math.Tanh (X));
   function Asinh (X : Real) return Real
   is (if Is_NaN (X) or else abs X = Infinity then X else Math.Arcsinh (X));
   function Acosh (X : Real) return Real
   is (if Is_NaN (X) or else X < 1.0
       then NaN
       elsif X = Infinity
       then X
       else Math.Arccosh (X));
   function Atanh (X : Real) return Real
   is (if Is_NaN (X) or else abs X > 1.0
       then NaN
       elsif abs X = 1.0
       then Copy_Sign (Infinity, X)
       else Math.Arctanh (X));

   function Hypot (X, Y : Real) return Real is
      A : constant Real := Real'Max (abs X, abs Y);
      B : constant Real := Real'Min (abs X, abs Y);
   begin
      if abs X = Infinity or else abs Y = Infinity then
         return Infinity;
      elsif Is_NaN (X) or else Is_NaN (Y) then
         return NaN;
      elsif A = 0.0 then
         return 0.0;
      end if;
      --  Round the f32 hypot once, as a native math function does.
      --  Separate f32 ratio and square rounding can lose a derivative bit.
      if Real'Digits < Long_Float'Digits then
         declare
            Ratio : constant Long_Float := Long_Float (B) / Long_Float (A);
         begin
            return
              Real (Long_Float (A) * Wide_Math.Sqrt (1.0 + Ratio * Ratio));
         end;
      end if;
      return A * Sqrt (1.0 + (B / A) * (B / A));
   end Hypot;

   function Erf_Small (X : Real) return Real;
   function Erf_Small (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
   begin
      if Is_NaN (X) then
         return X;
      end if;
      for N in 1 .. 128 loop
         Term := -Term * X * X / Real (N);
         declare
            Next : constant Real := Sum + Term / Real (2 * N + 1);
         begin
            exit when Next = Sum;
            Sum := Next;
         end;
      end loop;
      return (2.0 / Sqrt (Pi)) * Sum;
   end Erf_Small;

   function Erfc_Positive (X : Real) return Real;
   function Erfc_Positive (X : Real) return Real is
      B         : Real := X * X + 0.5;
      C         : Real := 1.0 / Real'Model_Small;
      D         : Real := 1.0 / B;
      H         : Real := D;
      A, Factor : Real;
   begin
      if Is_NaN (X) then
         return X;
      elsif X <= 1.5 then
         return 1.0 - Erf_Small (X);
      elsif X > Sqrt (-Ln (Real'Model_Small)) then
         return 0.0;
      end if;
      --  Continued fraction for the upper incomplete gamma at a = 1/2.
      for N in 1 .. 256 loop
         A := -Real (N) * (Real (N) - 0.5);
         B := B + 2.0;
         D := A * D + B;
         C := B + A / C;
         D := 1.0 / D;
         Factor := D * C;
         H := H * Factor;
         exit when abs (Factor - 1.0) <= Epsilon;
      end loop;
      return Exp (-X * X) * (X / Sqrt (Pi)) * H;
   end Erfc_Positive;

   function Erfc (X : Real) return Real
   is (if X < 0.0 then 2.0 - Erfc_Positive (-X) else Erfc_Positive (X));

   function Erf (X : Real) return Real
   is (if abs X > 1.5
       then Copy_Sign (1.0 - Erfc (abs X), X)
       else Erf_Small (X));

   function Sin_Pi (X : Real) return Real;
   function Sin_Pi (X : Real) return Real is
      N : constant Real := Round (X);
      R : constant Real := Sin (Pi * (X - N));
   begin
      return (if N - 2.0 * Floor (N / 2.0) = 0.0 then R else -R);
   end Sin_Pi;

   function Lgamma_Positive (X : Real) return Real;
   function Lgamma_Positive (X : Real) return Real is
      Y         : Real := X;
      Shift     : Real := 0.0;
      Z, Series : Real;
      type Coefficients is array (Positive range <>) of Real;
      --  Bernoulli numbers B(2n) / (2n * (2n - 1)).
      B         : constant Coefficients :=
        [1.0 / 12.0,
         -1.0 / 360.0,
         1.0 / 1260.0,
         -1.0 / 1680.0,
         1.0 / 1188.0,
         -691.0 / 360360.0,
         1.0 / 156.0,
         -3617.0 / 122400.0];
   begin
      while Y < 16.0 loop
         Shift := Shift - Ln (Y);
         Y := Y + 1.0;
      end loop;
      Z := (1.0 / Y) / Y;
      Series := B (B'Last);
      for I in reverse B'First .. B'Last - 1 loop
         Series := B (I) + Z * Series;
      end loop;
      return (Y - 0.5) * Ln (Y) - Y + 0.5 * Ln (2.0 * Pi) + Series / Y + Shift;
   end Lgamma_Positive;

   function Lgamma (X : Real) return Real is
   begin
      if Is_NaN (X) then
         return X;
      elsif abs X = Infinity or else X = 0.0 then
         return Infinity;
      elsif X < 0.0 then
         if Floor (X) = X then
            return Infinity;
         end if;
         return Ln (Pi) - Ln (abs Sin_Pi (X)) - Lgamma_Positive (1.0 - X);
      end if;
      return Lgamma_Positive (X);
   end Lgamma;

   function Tgamma (X : Real) return Real is
   begin
      if X = 0.0 then
         return Copy_Sign (Infinity, X);
      elsif X = -Infinity or else (X < 0.0 and then Floor (X) = X) then
         return NaN;
      elsif X < 0.0 then
         return Copy_Sign (Exp (Lgamma (X)), Sin_Pi (X));
      end if;
      return Exp (Lgamma (X));
   end Tgamma;
end Ricemath_Uncertain.Float_Helpers;
