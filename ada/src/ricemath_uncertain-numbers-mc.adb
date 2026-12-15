with Ada.Containers.Generic_Array_Sort;
with Ada.Unchecked_Conversion;

--  Native floating-point arithmetic cannot be proved in SPARK.

package body Ricemath_Uncertain.Numbers.MC
  with SPARK_Mode => Off
is
   use Interfaces;
   type Words is array (1 .. 4) of Unsigned_64;
   type Generator is record
      S         : Words;
      Has_Spare : Boolean := False;
      Spare     : Real := 0.0;
   end record;
   function Init (Seed : Unsigned_64) return Generator;
   function Init (Seed : Unsigned_64) return Generator is
      State : Unsigned_64 := Seed;
      Z     : Unsigned_64;
      R     : Generator := (S => [others => 0], others => <>);
   begin
      for I in R.S'Range loop
         State := State + 16#9E37_79B9_7F4A_7C15#;
         Z := State;
         Z := (Z xor Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
         Z := (Z xor Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
         R.S (I) := Z xor Shift_Right (Z, 31);
      end loop;
      return R;
   end Init;
   function Uniform (R : in out Generator) return Real;
   function Uniform (R : in out Generator) return Real is
      Result : constant Unsigned_64 := Rotate_Left (R.S (2) * 5, 7) * 9;
      T      : constant Unsigned_64 := Shift_Left (R.S (2), 17);
   begin
      R.S (3) := R.S (3) xor R.S (1);
      R.S (4) := R.S (4) xor R.S (2);
      R.S (2) := R.S (2) xor R.S (3);
      R.S (1) := R.S (1) xor R.S (4);
      R.S (3) := R.S (3) xor T;
      R.S (4) := Rotate_Left (R.S (4), 45);
      return
        Real
          (Long_Float (Shift_Right (Result, 11) + 1)
           / 9_007_199_254_740_992.0);
   end Uniform;
   function Normal (R : in out Generator) return Real;
   function Normal (R : in out Generator) return Real is
   begin
      if R.Has_Spare then
         R.Has_Spare := False;
         return R.Spare;
      end if;
      declare
         U    : constant Real := Uniform (R);
         V    : constant Real := Uniform (R);
         Pair : constant Math.Real_Pair := Math.Box_Muller (U, V);
      begin
         R.Spare := Pair.Second;
         R.Has_Spare := True;
         return Pair.First;
      end;
   end Normal;
   function Agrees_With
     (Item : Mc_Result; Linear : Uncertain; Rel_Tol : Real) return Boolean
   is (abs (Std_Dev (Linear) - Item.Std_Dev) <= Rel_Tol * Item.Std_Dev
       and then abs (Nominal (Linear) - Item.Mean) <= Rel_Tol * Item.Std_Dev);
   type Bits is mod 2**Long_Float'Size;
   function To_Bits is new Ada.Unchecked_Conversion (Long_Float, Bits);
   function Order (X : Real) return Bits;
   function Order (X : Real) return Bits is
      B    : constant Bits := To_Bits (Long_Float (X));
      Sign : constant Bits := 2**(Long_Float'Size - 1);
   begin
      return (if (B and Sign) /= 0 then not B else B or Sign);
   end Order;
   function Less (A, B : Real) return Boolean;
   function Less (A, B : Real) return Boolean
   is (Order (A) < Order (B));
   procedure Sort is new
     Ada.Containers.Generic_Array_Sort (Natural, Real, Real_Array, Less);
   function Rank (Samples, Per_Mille : Natural) return Positive;
   function Rank (Samples, Per_Mille : Natural) return Positive
   is (Positive'Max
         (1,
          (Samples / 1000)
          * Per_Mille
          + ((Samples mod 1000) * Per_Mille + 999) / 1000));
   function Monte_Carlo
     (Inputs  : Value_Vectors.Vector;
      F       : not null access function (X : Real_Array) return Real;
      Samples : Natural;
      Seed    : Unsigned_64) return Mc_Result
   is
      Count  : constant Natural := Natural (Inputs.Length);
      Lower  : Matrix (1 .. Count, 1 .. Count);
      Check  : constant Values_Result :=
        Cholesky (Covariance_Matrix (Inputs), Lower);
      Result : Mc_Result := (Samples, others => Scalar.NaN);
   begin
      if not Check.Success or else Samples = 0 then
         return Result;
      end if;
      declare
         R                    : Generator := Init (Seed);
         Z, X                 : Real_Array (1 .. Count);
         Ys                   : Real_Array (1 .. Samples);
         Sum, Squares, Offset : Real := 0.0;
         M                    : constant Real := Real (Samples);
      begin
         for Y of Ys loop
            for V of Z loop
               V := Normal (R);
            end loop;
            for I in X'Range loop
               Offset := 0.0;
               for J in 1 .. I loop
                  Offset := Offset + Lower (I, J) * Z (J);
               end loop;
               X (I) := Nominal (Inputs (I - 1)) + Offset;
            end loop;
            Y := F (X);
         end loop;
         for Y of Ys loop
            Sum := Sum + Y;
         end loop;
         Result.Mean := Sum / M;
         for Y of Ys loop
            Squares := Squares + (Y - Result.Mean) * (Y - Result.Mean);
         end loop;
         Result.Std_Dev := Scalar.Sqrt (Squares / (M - 1.0));
         Sort (Ys);
         Result.Low := Ys (Rank (Samples, 25));
         Result.High := Ys (Rank (Samples, 975));
         return Result;
      end;
   end Monte_Carlo;
end Ricemath_Uncertain.Numbers.MC;
