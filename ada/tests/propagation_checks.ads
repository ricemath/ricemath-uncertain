--  Native floating-point validation cannot be proved in SPARK.

generic
   type Real is digits <>;
package Propagation_Checks with SPARK_Mode => Off is
   procedure Run;
end Propagation_Checks;
