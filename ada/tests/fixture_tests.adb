with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;

package body Fixture_Tests is
   use AUnit.Assertions;

   Dir : constant String := "tests/fixtures/";

   procedure Check_Rows (Name : String; Expected : Natural);
   procedure Check_Rows (Name : String; Expected : Natural) is
   begin
      Assert
        (Fixture_Reader.Count_Rows (Dir & Name) = Expected,
         "row count of " & Name & " differs from the Go reader");
   end Check_Rows;

   --  The expected counts are those of the Go reader on the same files.
   procedure Row_Counts (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_Rows ("arith_o.jsonl", 2048);
      Check_Rows ("arith_x.jsonl", 2048);
      Check_Rows ("math_o.jsonl", 2494);
      Check_Rows ("math_x.jsonl", 2494);
      Check_Rows ("propagation.json", 12);
   end Row_Counts;

   procedure Bad_Row_Names_Line (T : in out Test) is
      pragma Unreferenced (T);
      File   : Ada.Text_IO.File_Type;
      Path   : constant String := "/tmp/ada_bad_fixture.jsonl";
      Caught : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "{""tolerance_rel"": 1e-13}");
      Ada.Text_IO.Put_Line (File, "{""id"": 0, ""d"": [1, 2]}");
      Ada.Text_IO.Put_Line (File, "{""id"": 1, ""d"": [1, 2}");
      Ada.Text_IO.Close (File);
      begin
         declare
            N : constant Natural := Fixture_Reader.Count_Rows (Path);
            pragma Unreferenced (N);
         begin
            null;
         end;
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Caught := True;
            Assert
              (Ada.Exceptions.Exception_Message (E)'Length > 5
               and then Ada.Exceptions.Exception_Message (E) (1 .. 6)
                        = "line 3",
               "message does not name line 3");
      end;
      Assert (Caught, "bad row not rejected");
   end Bad_Row_Names_Line;

   procedure Replay_Rule (T : in out Test) is
      pragma Unreferenced (T);
      Head : constant String := Fixture_Reader.Header (Dir & "math_x.jsonl");
      Row  : constant String := Fixture_Reader.Row (Dir & "arith_o.jsonl", 1);
   begin
      Assert
        (Fixture_Reader.Tolerance (Head, "tanh") > 1.0E-10
         and then Fixture_Reader.Tolerance (Head, "exp") < 1.0E-10,
         "tolerance override or default wrong");
      Assert
        (Fixture_Reader.Number (Row, "nominal") = 9.0, "nominal not read");
      Assert (Fixture_Reader.Within (1.0, 1.0 + 1.0E-14, 1.0E-13), "close");
      Assert (not Fixture_Reader.Within (1.0, 1.1, 1.0E-13), "far");
   end Replay_Rule;
end Fixture_Tests;
