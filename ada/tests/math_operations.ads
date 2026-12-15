with Ricemath_Uncertain.Math;
with Ricemath_Uncertain.Float_Helpers;
--  Native floating-point test operations cannot be proved in SPARK.

generic
   type Real is digits <>;
package Math_Operations with SPARK_Mode => Off is
   package M is new Ricemath_Uncertain.Math (Real);
   package H is new Ricemath_Uncertain.Float_Helpers (Real);
   procedure Run;
end Math_Operations;
