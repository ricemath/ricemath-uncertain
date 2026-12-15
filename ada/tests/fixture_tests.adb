with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Uncertain.Float_Math;

package body Fixture_Tests is
   use AUnit.Assertions;

   Dir : constant String := "tests/fixtures/";

   package Long_Math is new Ricemath_Uncertain.Float_Math (Long_Float);
   package Short_Math is new Ricemath_Uncertain.Float_Math (Float);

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

   generic
      with package M is new Ricemath_Uncertain.Float_Math (<>);
      Tol : Long_Float;
   procedure Check_Helpers;
   procedure Check_Helpers is
      use M;
      function Close (A : Long_Float; B : Long_Float) return Boolean is
        (Fixture_Reader.Within (A, B, Tol));
      function L (X : Real) return Long_Float is (Long_Float (X));
      Two : constant Real := 2.0;
   begin
      Assert (Close (L (Exp (Ln (Two))), 2.0), "exp ln");
      Assert (Close (L (Exp2 (Two)), 4.0), "exp2");
      Assert (Close (L (Log2 (Real (8.0))), 3.0), "log2");
      Assert (Close (L (Log10 (Real (1000.0))), 3.0), "log10");
      Assert (Close (L (Cbrt (Real (27.0))), 3.0), "cbrt");
      Assert (Close (L (Hypot (Real (3.0), Real (4.0))), 5.0), "hypot");
      Assert (Close (L (Pow (Two, Real (10.0))), 1024.0), "pow");
      Assert (Close (L (Round (Real (2.5))), 3.0), "round half away");
      Assert (Close (L (Floor (Real (-1.5))), -2.0), "floor");
      Assert (Close (L (Copysign (Two, Real (-1.0))), -2.0), "copysign");
      Assert
        (Close (L (Exp_M1 (Real (1.0E-8))), 1.000000005E-8),
         "expm1 small");
      Assert (Close (L (Ln_1p (Real (1.0E-8))), 9.99999995E-9), "ln1p small");
      Assert (Close (L (Asinh (Sinh (Two))), 2.0), "asinh sinh");
      Assert (Is_Nan (Ln (Real (-1.0))), "ln negative is nan");
      Assert (Is_Nan (Fmax (Of_Long (0.0) / Of_Long (0.0), Two)) = False,
              "fmax ignores nan");
   end Check_Helpers;

   procedure Check_Long is new Check_Helpers (Long_Math, 1.0E-13);
   procedure Check_Short is new Check_Helpers (Short_Math, 1.0E-5);

   procedure Float_Helpers (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_Long;
      Check_Short;
   end Float_Helpers;
end Fixture_Tests;
