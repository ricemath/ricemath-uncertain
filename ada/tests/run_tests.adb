with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with API_Tests;

procedure Run_Tests is
   use AUnit.Test_Suites;
   package Caller is new AUnit.Test_Caller (API_Tests.Test);
   function Suite return Access_Test_Suite;
   function Suite return Access_Test_Suite is
      Result : constant Access_Test_Suite := new Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create
           ("version and both real types",
            API_Tests.Version_And_Types'Access));
      Result.Add_Test
        (Caller.Create ("Rust error text", API_Tests.Error_Texts'Access));
      Result.Add_Test
        (Caller.Create
           ("scalar math in both real types", API_Tests.Scalar_Math'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
