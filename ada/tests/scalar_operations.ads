--  Native floating-point replay cannot be proved in SPARK.

package Scalar_Operations
  with SPARK_Mode => Off
is
   function Evaluate (Op : String; X, Y : Long_Float) return Long_Float;
end Scalar_Operations;
