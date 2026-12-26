with AUnit.Test_Fixtures;

--  Native floating-point validation cannot be proved in SPARK.

package Ratio_Checks
  with SPARK_Mode => Off
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_Fixture (T : in out Test);
   procedure Absent_Limits (T : in out Test);
   procedure Invalid_Input (T : in out Test);
   procedure Shared_Input (T : in out Test);
end Ratio_Checks;
