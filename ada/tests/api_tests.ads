with AUnit.Test_Fixtures;

package API_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_And_Types (T : in out Test);
   --  Native floating-point test arithmetic cannot be proved in SPARK.
   procedure Scalar_Math (T : in out Test)
   with SPARK_Mode => Off;
   procedure Error_Texts (T : in out Test);
end API_Tests;
