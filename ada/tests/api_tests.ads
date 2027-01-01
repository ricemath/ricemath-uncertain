with AUnit.Test_Fixtures;

package API_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_And_Types (T : in out Test);
   procedure Error_Texts (T : in out Test);
   procedure Text_Replay (T : in out Test);
   procedure Propagation (T : in out Test);
end API_Tests;
