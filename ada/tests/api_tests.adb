with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Uncertain.Numbers;
with Ricemath_Uncertain.Numbers.MC;
with AUnit.Assertions;
with Ricemath_Uncertain;
with Ricemath_Uncertain.Float_Types;
with Ricemath_Uncertain.Long_Float_Types;
with Ricemath_Uncertain.Results;

package body API_Tests is
   use AUnit.Assertions;
   use Ricemath_Uncertain;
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
      function Setting (Path, Marker : String) return Long_Float;
      function Setting (Path, Marker : String) return Long_Float is
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               Pos  : constant Natural :=
                 Ada.Strings.Fixed.Index (Line, Marker);
               Last : Natural;
            begin
               if Pos /= 0 then
                  Last := Pos + Marker'Length;
                  while Last <= Line'Last
                    and then Line (Last) in '0' .. '9' | '.' | 'e' | '-'
                  loop
                     Last := Last + 1;
                  end loop;
                  Ada.Text_IO.Close (File);
                  return
                    Long_Float'Value (Line (Pos + Marker'Length .. Last - 1));
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         raise Program_Error with Marker;
      end Setting;
      generic
         type Real is digits <>;
      procedure Check;
      procedure Check is
         package N is new Ricemath_Uncertain.Numbers (Real);
         package MC is new N.MC;
         use N;
         Tol       : constant Real :=
           Real'Max
             (Real (Setting ("docs/core-spec.md", "relative tolerance ")),
              16.0 * Real'Model_Epsilon);
         Agreement : constant Real :=
           Real (Setting ("docs/monte-carlo.md", "agreement tolerance "));
         Count     : constant Natural :=
           Natural (Setting ("docs/monte-carlo.md", "linear sample count "));
         X         : constant Uncertain := New_Input (3.0, 0.4).Value;
         Y         : constant Uncertain := New_Input (4.0, 0.3).Value;
         procedure Close (A, B : Real);
         procedure Close (A, B : Real) is
         begin
            Assert
              (abs (A - B) <= Tol * Real'Max (1.0, abs B), "analytic route");
         end Close;
         function Linear (V : Real_Array) return Real;
         function Linear (V : Real_Array) return Real
         is (3.0 * V (1) - 2.0 * V (2) + 0.5 * V (3) + 1.0);
         function Exponential (V : Real_Array) return Real;
         function Exponential (V : Real_Array) return Real
         is (Scalar.Exp (V (1)));
         function Constant_F (V : Real_Array) return Real;
         function Constant_F (V : Real_Array) return Real is
            pragma Unreferenced (V);
         begin
            return 4.0;
         end Constant_F;
         Inputs    : Value_Vectors.Vector;
      begin
         --  Given shared inputs, when combined, then identities cancel.
         Close (Std_Dev (X - X), 0.0);
         Close (Std_Dev (X / X), 0.0);
         Assert (Derivatives (X - X)'Length = 0, "zero derivatives discarded");
         Assert
           (Derivatives (X) (1).Id = Derivatives (X) (1).Id, "copy identity");
         Assert
           (Derivatives (X) (1).Id /= Derivatives (Y) (1).Id,
            "independent identity");
         Close (Nominal ((Y + X) + (X - Y)), 6.0);
         Close (Std_Dev (X + Y), 0.5);
         Close (Variance (2.0 * X), 0.64);
         Close (Covariance (X, X + Y), Variance (X));
         Close (Correlation (X, X), 1.0);
         Close (Correlation (X, -X), -1.0);
         Assert
           (Scalar.Is_NaN (Correlation (Exact (1.0), X)),
            "zero sigma correlation");
         Assert (not New_Input (0.0, -1.0).Success, "negative sigma");
         Assert (not New_Input (0.0, Scalar.NaN).Success, "NaN sigma");
         Close (Std_Dev (New_Input (0.0, -0.0).Value), 0.0);
         --  Given a Gram matrix, when factored, then covariance round trips.
         declare
            Means  : constant Real_Array := [1.0, 2.0, 3.0];
            Cov    : constant Matrix :=
              [[4.0, 2.0, -2.0], [2.0, 10.0, 5.0], [-2.0, 5.0, 21.0]];
            V      : constant Values_Result := Correlated_Values (Means, Cov);
            Actual : constant Matrix := Covariance_Matrix (V.Value);
         begin
            for I in 1 .. 3 loop
               for J in 1 .. 3 loop
                  Close (Actual (I, J), Cov (I, J));
               end loop;
            end loop;
            for K in 1 .. 1000 loop
               declare
                  A         : constant Real := Real (K mod 17) / 17.0;
                  B         : constant Real := Real (K mod 13) / 13.0;
                  C         : constant Real := Real (K mod 11) / 11.0;
                  Out_Value : constant Uncertain :=
                    A * V.Value (0) + B * V.Value (1) + C * V.Value (2);
               begin
                  Close
                    (Variance (Out_Value),
                     (2.0 * A + B - C)
                     **2
                     + (3.0 * B + 2.0 * C)**2
                     + (4.0 * C)**2);
               end;
            end loop;
         end;
         declare
            Means : constant Real_Array := [0.0, 0.0];
            procedure Bad (Cov : Matrix; Expected : Error_Kind);
            procedure Bad (Cov : Matrix; Expected : Error_Kind) is
               R : constant Values_Result := Correlated_Values (Means, Cov);
            begin
               Assert
                 (not R.Success and then R.Kind = Expected,
                  "matrix error order");
            end Bad;
         begin
            Bad ([[1.0]], Dimension_Mismatch);
            Bad ([[Scalar.NaN, 1.0], [0.0, 1.0]], Non_Finite_Covariance);
            Bad ([[1.0, 1.0], [0.0, 1.0]], Not_Symmetric);
            Bad ([[-1.0, 0.0], [0.0, 1.0]], Not_Positive_Semidefinite);
            Bad ([[0.0, 1.0], [1.0, 1.0]], Not_Positive_Semidefinite);
            Bad ([[1.0, 2.0], [2.0, 1.0]], Not_Positive_Semidefinite);
         end;
         --  Given normal inputs, when sampled, then linear and closed forms
         --  agree.
         Inputs :=
           Correlated_Values
             ([2.0, 1.0, -0.5],
              [[0.09, 0.0, 0.0], [0.0, 0.04, 0.012], [0.0, 0.012, 0.09]])
             .Value;
         declare
            L : constant Uncertain :=
              3.0 * Inputs (0) - 2.0 * Inputs (1) + 0.5 * Inputs (2) + 1.0;
            R : constant Mc_Result :=
              MC.Monte_Carlo (Inputs, Linear'Access, Count, 20261129);
         begin
            Assert (MC.Agrees_With (R, L, Agreement), "linear MC agreement");
            Assert
              (R.Low < Nominal (L) and then Nominal (L) < R.High, "quantiles");
            Assert
              (not MC.Agrees_With (R, L + 100.0, Agreement),
               "mean also checked");
            Assert (not MC.Agrees_With (R, L, Scalar.NaN), "NaN tolerance");
         end;
         Inputs.Clear;
         Inputs.Append (New_Input (1.0, 0.5).Value);
         declare
            R              : constant Mc_Result :=
              MC.Monte_Carlo (Inputs, Exponential'Access, Count, 20261129);
            Expected_Mean  : constant Real := Scalar.Exp (1.125);
            Expected_Sigma : constant Real :=
              Expected_Mean * Scalar.Sqrt (Scalar.Exp_M1 (0.25));
            A              : constant Mc_Result :=
              MC.Monte_Carlo (Inputs, Exponential'Access, 100, 7);
            B              : constant Mc_Result :=
              MC.Monte_Carlo (Inputs, Exponential'Access, 100, 7);
            C              : constant Mc_Result :=
              MC.Monte_Carlo (Inputs, Exponential'Access, 100, 8);
         begin
            Assert
              (abs (R.Mean / Expected_Mean - 1.0) <= Agreement,
               "lognormal mean");
            Assert
              (abs (R.Std_Dev / Expected_Sigma - 1.0) <= Agreement,
               "lognormal sigma");
            Assert
              (not MC.Agrees_With (R, Exp (Inputs (0)), Agreement),
               "nonlinear check");
            Assert (A = B and then A /= C, "seed determinism");
         end;
         Inputs.Clear;
         declare
            R    : constant Mc_Result :=
              MC.Monte_Carlo (Inputs, Constant_F'Access, 100, 1);
            Zero : constant Mc_Result :=
              MC.Monte_Carlo (Inputs, Constant_F'Access, 0, 1);
            One  : constant Mc_Result :=
              MC.Monte_Carlo (Inputs, Constant_F'Access, 1, 1);
         begin
            Assert (R = (100, 4.0, 0.0, 4.0, 4.0), "constant draws");
            Assert (Scalar.Is_NaN (Zero.Mean), "zero draws");
            Assert (Scalar.Is_NaN (One.Std_Dev), "one draw");
         end;
         Inputs.Append (New_Input (0.0, Scalar.Infinity).Value);
         Assert
           (Scalar.Is_NaN
              (MC.Monte_Carlo (Inputs, Constant_F'Access, 100, 1).Std_Dev),
            "invalid covariance");
      end Check;
      procedure Wide is new Check (Long_Float);
      procedure Narrow is new Check (Float);
   begin
      Wide;
      Narrow;
   end Propagation;
end API_Tests;
