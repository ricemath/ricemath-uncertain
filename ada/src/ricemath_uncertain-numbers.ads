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
   type Uncertain (Input_Count : Natural) is private;
   subtype Uncertain_N is Uncertain;

   type Mc_Result is record
      Samples                  : Natural := 0;
      Mean, Std_Dev, Low, High : Real := 0.0;
   end record;
private
   type Id_Array is array (Natural range <>) of Var_Id;
   type Uncertain (Input_Count : Natural) is record
      Nominal     : Real := 0.0;
      Ids         : Id_Array (1 .. Input_Count);
      Derivatives : Real_Array (1 .. Input_Count) := [others => 0.0];
      Std_Devs    : Real_Array (1 .. Input_Count) := [others => 0.0];
   end record;
end Ricemath_Uncertain.Numbers;
