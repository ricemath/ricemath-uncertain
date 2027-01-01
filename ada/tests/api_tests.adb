with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Characters.Latin_1;
with Ricemath_Uncertain.Text;
with Propagation_Checks;
with Edge_Checks;
with AUnit.Assertions;
with Ricemath_Uncertain;
with Ricemath_Uncertain.Float_Types;
with Ricemath_Uncertain.Long_Float_Types;
with Ricemath_Uncertain.Results;

package body API_Tests is
   use AUnit.Assertions;
   use Ricemath_Uncertain;
   procedure Text_Replay (T : in out Test) is
      pragma Unreferenced (T);
      use Ada.Strings.Fixed;
      package Text renames Ricemath_Uncertain.Text;
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      --  Given the shared data, when text calls replay, then both forms agree.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/plain_api.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Tab   : constant Natural :=
              Index (Line, "" & Ada.Characters.Latin_1.HT);
            Open  : constant Natural := Index (Line, "(");
            Comma : constant Natural := Index (Line, ",");
            Quote : constant Natural := Index (Line, """");
         begin
            if Index (Line, "format_uncertain(") = 1 then
               declare
                  Last : constant Natural :=
                    Index (Line (Comma + 1 .. Line'Last), ",");
                  V    : constant Long_Float :=
                    Long_Float'Value (Line (Open + 1 .. Comma - 1));
                  U    : constant Long_Float :=
                    Long_Float'Value (Line (Comma + 1 .. Last - 1));
               begin
                  Assert
                    (Text.Format (V, U) = Line (Quote + 1 .. Line'Last - 2),
                     "format replay differs");
               end;
               Count := Count + 1;
            elsif Index (Line, "parse_uncertain(") = 1 then
               declare
                  End_Quote : constant Natural :=
                    Index (Line (Quote + 1 .. Line'Last), """");
                  Pair      : constant Text.Parsed_Value :=
                    Text.Parse (Line (Quote + 1 .. End_Quote - 1));
                  Start     : constant Natural := Tab + 5;
                  Mid       : constant Natural :=
                    Index (Line (Start .. Line'Last), ",");
                  V         : constant Long_Float :=
                    Long_Float'Value (Line (Start .. Mid - 1));
                  U         : constant Long_Float :=
                    Long_Float'Value (Line (Mid + 1 .. Line'Last - 2));
               begin
                  Assert
                    (abs (Pair.Value - V) <= Long_Float'Model_Epsilon * abs V,
                     "parse nominal differs");
                  Assert
                    (abs (Pair.Uncertainty - U)
                     <= Long_Float'Model_Epsilon * abs U,
                     "parse uncertainty differs");
               end;
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count = 4, "text replay must cover four rows");
      --  A decimal-arithmetic oracle is independent of the shared API
      --  examples.
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/fixtures/format.json");
      Count := 0;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            function Field (Key : String) return String;
            function Field (Key : String) return String is
               Start : constant Natural := Index (Line, """" & Key & """: ");
               First : constant Positive := Start + Key'Length + 4;
               Stop  : constant Natural :=
                 Index (Line (First .. Line'Last), ",");
            begin
               return Trim (Line (First .. Stop - 1), Ada.Strings.Both);
            end Field;
         begin
            if Index (Line, """style"": ""PlusMinus""") /= 0
              and then Index (Line, """exponent"": ""Never""") /= 0
              and then Index (Line, """always_sign"": false") /= 0
            then
               declare
                  V     : constant Long_Float :=
                    Long_Float'Value (Field ("v"));
                  U     : constant Long_Float :=
                    Long_Float'Value (Field ("u"));
                  D     : constant Positive :=
                    Positive'Value (Field ("digits"));
                  Start : constant Positive :=
                    Index (Line, """text"": """) + 9;
                  Stop  : constant Positive :=
                    Index (Line (Start .. Line'Last), """");
               begin
                  Assert
                    (Text.Format (V, U, D) = Line (Start .. Stop - 1),
                     "decimal oracle replay differs: " & Line);
               end;
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count > 0, "decimal oracle replay must cover rows");
      for I in 1 .. 4 loop
         begin
            declare
               Pair : constant Text.Parsed_Value :=
                 Text.Parse
                   ((case I is
                       when 1      => "",
                       when 2      => "1(2",
                       when 3      => "1+/- -2",
                       when others => "1junk"));
            begin
               Assert (Pair.Uncertainty < 0.0, "bad text accepted");
            end;
         exception
            when Constraint_Error =>
               null;
         end;
      end loop;
   end Text_Replay;

   procedure Check_Count (Actual, Expected : Natural);
   procedure Check_Count (Actual, Expected : Natural) is
   begin
      Assert (Actual = Expected, "integer constant differs");
   end Check_Count;
   procedure Check_Text (Actual, Expected : String);
   procedure Check_Text (Actual, Expected : String) is
   begin
      Assert (Actual = Expected, "text differs");
   end Check_Text;
   procedure Version_And_Types (T : in out Test) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
      package Float_Results is new Results (Float);
      package Long_Results is new Results (Long_Float);
      F     : constant Float_Results.Result := (True, Invalid_Std_Dev, 0, 1.0);
      L     : constant Long_Results.Result := (True, Invalid_Std_Dev, 0, 1.0);
      Bad   : constant Float_Results.Result :=
        (False,
         Invalid_Std_Dev,
         0,
         (Kind => Invalid_Std_Dev, Message_Length => 0));
      MC_F  : constant Float_Types.Mc_Result := (others => <>);
      MC_L  : constant Long_Float_Types.Mc_Result := (others => <>);
   begin
      --  Given Cargo.toml, when Version is read, then it matches the crate.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Version & """" then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version differs from Cargo.toml");
      --  Given both real types, when constants are read, then Rust agrees.
      Check_Count (Float_Types.Batch_Chunk, 64);
      Check_Count (Long_Float_Types.Batch_Chunk, 64);
      Check_Text (Float_Types.Version, Version);
      Check_Text (Long_Float_Types.Version, Version);
      Assert (F.Value = 1.0 and L.Value = 1.0, "result value");
      Check_Text
        (Error_Text (Bad.Failure),
         "standard deviation must be nonnegative and not NaN");
      Assert (MC_F.Samples = 0 and MC_L.Samples = 0, "sample count");
   end Version_And_Types;

   procedure Error_Texts (T : in out Test) is
      pragma Unreferenced (T);
      procedure Check (Item : Error; Expected : String);
      procedure Check (Item : Error; Expected : String) is
      begin
         Assert (Error_Text (Item) = Expected, Expected);
      end Check;
   begin
      --  Given each Rust error, when displayed, then the text is unchanged.
      Check
        ((Kind => Invalid_Std_Dev, Message_Length => 0),
         "standard deviation must be nonnegative and not NaN");
      Check
        ((Kind => Dimension_Mismatch, Message_Length => 0),
         "covariance dimensions do not match nominal values");
      Check
        ((Kind => Non_Finite_Covariance, Message_Length => 0),
         "covariance entries must be finite");
      Check
        ((Kind => Not_Symmetric, Message_Length => 0),
         "covariance matrix is not symmetric");
      Check
        ((Kind => Not_Positive_Semidefinite, Message_Length => 0),
         "covariance matrix is not positive semidefinite");
      Check
        ((Kind => Var_Id_Exhausted, Message_Length => 0),
         "independent input identities exhausted");
      Check
        ((Length_Mismatch, 0, 2, 3, 4),
         "batch length mismatch: a 2, b 3, out 4");
      Check
        ((Length_Mismatch, 0, 0, 0, 0),
         "batch length mismatch: a 0, b 0, out 0");
      Check ((Step_Required, 0, 0), "input 0 is zero and needs a step");
      Check ((Invalid_Step, 0, 12), "invalid step for input 12");
      Check
        ((Non_Finite_Result, 0, False, 0, False),
         "non-finite value at the centre");
      Check
        ((Non_Finite_Result, 0, False, 5, True),
         "non-finite value at the centre");
      Check
        ((Non_Finite_Result, 0, True, 3, True),
         "non-finite value at input 3, plus step");
      Check
        ((Non_Finite_Result, 0, True, 3, False),
         "non-finite value at input 3, minus step");
      Check ((Function_Error, 4, "oops"), "function error: oops");
      Check ((Function_Error, 0, ""), "function error: ");
   end Error_Texts;
   procedure Propagation (T : in out Test) is
      pragma Unreferenced (T);
      package Wide is new Propagation_Checks (Long_Float);
      package Narrow is new Propagation_Checks (Float);
      package Wide_Edges is new Edge_Checks (Long_Float);
      package Narrow_Edges is new Edge_Checks (Float);
   begin
      Wide_Edges.Run;
      Narrow_Edges.Run;
      Wide.Run;
      Narrow.Run;
   end Propagation;
end API_Tests;
