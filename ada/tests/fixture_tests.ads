with AUnit.Test_Fixtures;

package Fixture_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Row_Counts (T : in out Test);
   procedure Bad_Row_Names_Line (T : in out Test);
   procedure Scalar_Helpers (T : in out Test);
   procedure Replay_Rule (T : in out Test);
end Fixture_Tests;
