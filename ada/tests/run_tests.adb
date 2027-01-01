with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with API_Tests;
with Doc_Checks;
with Combine_Checks;
with Fit_Checks;
with Ratio_Checks;

procedure Run_Tests is
   use AUnit.Test_Suites;
   package Caller is new AUnit.Test_Caller (API_Tests.Test);
   package Doc_Caller is new AUnit.Test_Caller (Doc_Checks.Test);
   package Fit_Caller is new AUnit.Test_Caller (Fit_Checks.Test);
   package Combine_Caller is new AUnit.Test_Caller (Combine_Checks.Test);
   package Ratio_Caller is new AUnit.Test_Caller (Ratio_Checks.Test);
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
           ("propagation and Monte Carlo", API_Tests.Propagation'Access));
      Result.Add_Test
        (Doc_Caller.Create
           ("Ada page example", Doc_Checks.Example_Matches_Page'Access));
      Result.Add_Test
        (Doc_Caller.Create
           ("Ada page functions",
            Doc_Checks.Every_Function_Has_Section'Access));
      Result.Add_Test
        (Fit_Caller.Create
           ("fit replay of the reference file",
            Fit_Checks.Replay_Fixture'Access));
      Result.Add_Test
        (Fit_Caller.Create
           ("fit invalid input", Fit_Checks.Invalid_Input'Access));
      Result.Add_Test
        (Fit_Caller.Create
           ("fit overflowing prediction",
            Fit_Checks.Overflowing_Prediction'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("combine replay of the reference file",
            Combine_Checks.Replay_Fixture'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("combine invalid input", Combine_Checks.Invalid_Input'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("agreement and mean of values",
            Combine_Checks.Agreement_And_Mean_Of'Access));
      Result.Add_Test
        (Ratio_Caller.Create
           ("ratio interval replay of the reference file",
            Ratio_Checks.Replay_Fixture'Access));
      Result.Add_Test
        (Ratio_Caller.Create
           ("ratio interval absent limits",
            Ratio_Checks.Absent_Limits'Access));
      Result.Add_Test
        (Ratio_Caller.Create
           ("ratio interval invalid input",
            Ratio_Checks.Invalid_Input'Access));
      Result.Add_Test
        (Ratio_Caller.Create
           ("ratio interval of values with a shared input",
            Ratio_Checks.Shared_Input'Access));
      Result.Add_Test
        (Caller.Create ("text replay", API_Tests.Text_Replay'Access));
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
