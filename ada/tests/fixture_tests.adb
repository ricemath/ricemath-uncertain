with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Uncertain.Long_Float_Types;
with Ricemath_Uncertain.Float_Types;

package body Fixture_Tests is
   use AUnit.Assertions;

   type Long_Float_Array is array (Positive range <>) of Long_Float;

   Dir : constant String := "tests/fixtures/";

   procedure Check_Rows (Name : String; Expected : Natural);
   procedure Check_Rows (Name : String; Expected : Natural) is
   begin
      Assert
        (Fixture_Reader.Count_Rows (Dir & Name) = Expected,
         "row count of " & Name & " differs from the Go reader");
   end Check_Rows;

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

   --  Given the Go test points, helpers preserve identities and domains.
   procedure Scalar_Helpers (T : in out Test) is
      pragma Unreferenced (T);
      package H renames Ricemath_Uncertain.Long_Float_Types.Scalar;
      package F renames Ricemath_Uncertain.Float_Types.Scalar;
      Head : constant String := Fixture_Reader.Header (Dir & "math_o.jsonl");
      Tol  : constant Long_Float := Fixture_Reader.Tolerance (Head, "");
      procedure Near (Actual, Expected : Long_Float);
      procedure Near (Actual, Expected : Long_Float) is
      begin
         Assert
           (Fixture_Reader.Within (Actual, Expected, Tol),
            Long_Float'Image (Actual) & " /= " & Long_Float'Image (Expected));
      end Near;
   begin
      for X of Long_Float_Array'(2.0, 4.0, 8.0) loop
         Near (H.Exp (H.Ln (X)), X);
         Near (H.Exp2 (H.Log2 (X)), X);
         Near (H.Pow (X, 2.0), X * X);
         Near (H.Cbrt (-X * X * X), -X);
         Near (H.Exp_M1 (H.Ln_1p (X)), X);
         Near (H.Log10 (H.Pow (10.0, X)), X);
      end loop;
      Assert (H.Exp (-H.Infinity) = 0.0, "exp negative infinity");
      Assert (H.Exp (H.Infinity) = H.Infinity, "exp infinity");
      Assert (H.Sinh (-H.Infinity) = -H.Infinity, "sinh infinity");
      Assert (H.Cosh (-H.Infinity) = H.Infinity, "cosh infinity");
      Assert (H.Is_NaN (H.Cosh (H.NaN)), "cosh NaN");
      Near (H.Hypot (3.0, 4.0), 5.0);
      Near (H.Tgamma (0.5), H.Sqrt (H.Pi));
      Near (H.Tgamma (8.0), 5040.0);
      Near (H.Lgamma (8.0), H.Ln (5040.0));
      Near (H.Erf (0.5) + H.Erfc (0.5), 1.0);
      Near (H.Sin (H.Asin (0.5)), 0.5);
      Near (H.Cos (H.Acos (0.5)), 0.5);
      Near (H.Tan (H.Atan (0.5)), 0.5);
      Near (H.Atan2 (3.0, 4.0), H.Atan (3.0 / 4.0));
      Near (H.Sinh (H.Asinh (0.5)), 0.5);
      Near (H.Cosh (H.Acosh (1.5)), 1.5);
      Near (H.Tanh (H.Atanh (0.5)), 0.5);
      Near (H.Floor (-0.5), -1.0);
      Near (H.Round (-0.5), -1.0);
      Near (H.Fabs (-0.5), 0.5);
      Near (H.Copy_Sign (2.0, -0.0), -2.0);
      Near (H.Fmax (H.NaN, 2.0), 2.0);
      Near (H.Fmax (2.0, H.NaN), 2.0);
      Near (H.Pow (-1.0, H.Infinity), 1.0);
      Assert (H.Pow (-H.Infinity, 0.5) = H.Infinity, "power infinity");
      Assert (H.Is_NaN (H.Sqrt (-1.0)), "sqrt domain");
      Assert (H.Is_NaN (H.Ln (-1.0)), "log domain");
      Assert (H.Ln (0.0) = -H.Infinity, "log zero");
      Assert (H.Hypot (H.Infinity, H.NaN) = H.Infinity, "hypot inf");
      Assert (H.Is_NaN (H.Fmax (H.NaN, H.NaN)), "fmax nan");
      Assert
        (F.Sqrt (4.0) = 2.0 and then F.Cbrt (-8.0) = -2.0, "Float instance");
   end Scalar_Helpers;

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
      Assert
        (Fixture_Reader.Within
           (Fixture_Reader.Number ("{""v"":""nan""}", "v"),
            Ricemath_Uncertain.Long_Float_Types.Scalar.NaN,
            0.0),
         "NaN number and replay");
      Assert
        (Fixture_Reader.Within
           (Fixture_Reader.Number ("{""v"":""-inf""}", "v"),
            -Ricemath_Uncertain.Long_Float_Types.Scalar.Infinity,
            0.0),
         "infinity number and replay");
      Assert (Fixture_Reader.Within (1.0, 1.0 + 1.0E-14, 1.0E-13), "close");
      Assert (not Fixture_Reader.Within (1.0, 1.1, 1.0E-13), "far");
   end Replay_Rule;
end Fixture_Tests;
