with AUnit.Test_Fixtures;

--  Native floating-point validation cannot be proved in SPARK.

package Fit_Checks
  with SPARK_Mode => Off
is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_Fixture (T : in out Test);
   procedure Invalid_Input (T : in out Test);
   procedure Overflowing_Prediction (T : in out Test);
end Fit_Checks;
