with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Uncertain;
with Ricemath_Uncertain.Float_Types;
with Ricemath_Uncertain.Long_Float_Types;
with Ricemath_Uncertain.Results;
package body API_Tests is
   use AUnit.Assertions;
   use Ricemath_Uncertain;
   procedure Version_And_Types (T : in out Test) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Found : Boolean := False;
      package Float_Results is new Results (Float);
      package Long_Results is new Results (Long_Float);
      F : constant Float_Results.Result := (True, 1.0);
      L : constant Long_Results.Result := (True, 1.0);
      Bad : constant Float_Results.Result :=
        (False, (Kind => Invalid_Std_Dev));
      MC_F : Float_Types.Mc_Result;
      MC_L : Long_Float_Types.Mc_Result;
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
      Assert (Float_Types.Batch_Chunk = 64, "Float batch chunk");
      Assert (Long_Float_Types.Batch_Chunk = 64, "Long_Float batch chunk");
      Assert (Float_Types.Version = Version, "Float version");
      Assert (Long_Float_Types.Version = Version, "Long_Float version");
      Assert (F.Value = 1.0 and L.Value = 1.0, "result value");
      Assert (Bad.Failure.Kind = Invalid_Std_Dev, "result error");
      Assert (MC_F.Samples = 0 and MC_L.Samples = 0, "sample count");
   end Version_And_Types;

   procedure Error_Texts (T : in out Test) is
      pragma Unreferenced (T);
      procedure Check (Item : Error; Expected : String) is
      begin
         Assert (Error_Text (Item) = Expected, Expected);
      end Check;
   begin
      --  Given each Rust error, when displayed, then the text is unchanged.
      Check ((Kind => Invalid_Std_Dev),
             "standard deviation must be nonnegative and not NaN");
      Check ((Kind => Dimension_Mismatch),
             "covariance dimensions do not match nominal values");
      Check ((Kind => Non_Finite_Covariance),
             "covariance entries must be finite");
      Check ((Kind => Not_Symmetric), "covariance matrix is not symmetric");
      Check ((Kind => Not_Positive_Semidefinite),
             "covariance matrix is not positive semidefinite");
      Check ((Kind => Var_Id_Exhausted),
             "independent input identities exhausted");
      Check ((Length_Mismatch, 0, 2, 3, 4),
             "batch length mismatch: a 2, b 3, out 4");
      Check ((Length_Mismatch, 0, 0, 0, 0),
             "batch length mismatch: a 0, b 0, out 0");
      Check ((Step_Required, 0, 0), "input 0 is zero and needs a step");
      Check ((Invalid_Step, 0, 12), "invalid step for input 12");
      Check ((Non_Finite_Result, 0, False, 0, False),
             "non-finite value at the centre");
      Check ((Non_Finite_Result, 0, False, 5, True),
             "non-finite value at the centre");
      Check ((Non_Finite_Result, 0, True, 3, True),
             "non-finite value at input 3, plus step");
      Check ((Non_Finite_Result, 0, True, 3, False),
             "non-finite value at input 3, minus step");
      Check ((Function_Error, 4, "oops"), "function error: oops");
      Check ((Function_Error, 0, ""), "function error: ");
   end Error_Texts;
end API_Tests;
