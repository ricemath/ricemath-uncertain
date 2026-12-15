with AUnit.Test_Fixtures;

package Doc_Checks is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Example_Matches_Page (T : in out Test);
   procedure Every_Function_Has_Section (T : in out Test);
end Doc_Checks;
