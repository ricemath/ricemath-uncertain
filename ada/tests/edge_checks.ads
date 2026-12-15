--  Native floating-point validation cannot be proved in SPARK.

generic
   type Real is digits <>;
package Edge_Checks with SPARK_Mode => Off is
   procedure Run;
end Edge_Checks;
