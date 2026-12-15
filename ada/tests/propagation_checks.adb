with Ada.Text_IO;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Ricemath_Uncertain.Numbers;
with Ricemath_Uncertain.Numbers.MC;
--  Native floating-point validation cannot be proved in SPARK.

package body Propagation_Checks
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ricemath_Uncertain;
   function Setting (Path, Marker : String) return Long_Float;
   function Setting (Path, Marker : String) return Long_Float is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Pos  : constant Natural := Ada.Strings.Fixed.Index (Line, Marker);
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
   package N is new Ricemath_Uncertain.Numbers (Real);
   package MC is new N.MC;
   use N;
   Tol       : constant Real :=
     Real'Max
       (Real (Setting ("docs/core-spec.md", "relative tolerance ")),
        Real (Setting ("docs/f32.md", "f32 rule factor "))
        * Real'Model_Epsilon);
   Agreement : constant Real :=
     Real (Setting ("docs/monte-carlo.md", "agreement tolerance "));
   Count     : constant Natural :=
     Natural (Setting ("docs/monte-carlo.md", "linear sample count "));
   X         : constant Uncertain := New_Input (3.0, 0.4).Value;
   Y         : constant Uncertain := New_Input (4.0, 0.3).Value;
   procedure Close (A, B : Real);
   procedure Close (A, B : Real) is
   begin
      Assert (abs (A - B) <= Tol * Real'Max (1.0, abs B), "analytic route");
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
   procedure Identities;
   procedure Identities is
   begin
      --  Given shared inputs, when combined, then identities cancel.
      Close (Std_Dev (X - X), 0.0);
      Close (Std_Dev (X / X), 0.0);
      Assert (Derivatives (X - X)'Length = 0, "zero derivatives discarded");
      Assert
        (Derivatives (2.0 * X) (1).Id = Derivatives (X) (1).Id,
         "copy identity");
      Close (Derivatives (2.0 * X) (1).Slope, 2.0);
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
   end Identities;
   procedure Matrix_Cases;
   procedure Matrix_Cases is
   begin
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
   end Matrix_Cases;
   procedure Invalid_Inputs;
   procedure Invalid_Inputs is
   begin
      declare
         Means : constant Real_Array := [0.0, 0.0];
         procedure Bad (Cov : Matrix; Expected : Error_Kind);
         procedure Bad (Cov : Matrix; Expected : Error_Kind) is
            R : constant Values_Result := Correlated_Values (Means, Cov);
         begin
            Assert
              (not R.Success and then R.Kind = Expected, "matrix error order");
         end Bad;
      begin
         Bad ([[1.0]], Dimension_Mismatch);
         Bad ([[Scalar.NaN, 1.0], [0.0, 1.0]], Non_Finite_Covariance);
         Bad ([[1.0, 1.0], [0.0, 1.0]], Not_Symmetric);
         Bad ([[-1.0, 0.0], [0.0, 1.0]], Not_Positive_Semidefinite);
         Bad ([[0.0, 1.0], [1.0, 1.0]], Not_Positive_Semidefinite);
         Bad ([[1.0, 2.0], [2.0, 1.0]], Not_Positive_Semidefinite);
      end;
   end Invalid_Inputs;
   procedure Linear_MC;
   procedure Linear_MC is
   begin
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
           (not MC.Agrees_With (R, L + 100.0, Agreement), "mean also checked");
         Assert (not MC.Agrees_With (R, L, Scalar.NaN), "NaN tolerance");
      end;
   end Linear_MC;
   procedure Exponential_MC;
   procedure Exponential_MC is
   begin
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
           (abs (R.Mean / Expected_Mean - 1.0) <= Agreement, "lognormal mean");
         Assert
           (abs (R.Std_Dev / Expected_Sigma - 1.0) <= Agreement,
            "lognormal sigma");
         Assert
           (not MC.Agrees_With (R, Exp (Inputs (0)), Agreement),
            "nonlinear check");
         Assert (A = B and then A /= C, "seed determinism");
      end;
   end Exponential_MC;
   procedure Degenerate_MC;
   procedure Degenerate_MC is
   begin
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
   end Degenerate_MC;
   procedure Exact_Summary;
   procedure Exact_Summary is
      Calls : Natural := 0;
      function Sequence (V : Real_Array) return Real;
      function Sequence (V : Real_Array) return Real is
         pragma Unreferenced (V);
      begin
         Calls := Calls + 1;
         return Real ((Calls * 3) mod 4 + 1);
      end Sequence;
      Empty : constant Value_Vectors.Vector := Value_Vectors.Empty_Vector;
      R     : constant Mc_Result :=
        MC.Monte_Carlo (Empty, Sequence'Access, 4, 1);
      Zero  : constant Mc_Result :=
        MC.Monte_Carlo (Empty, Sequence'Access, 0, 1);
   begin
      Assert
        (Calls = 4 and then Scalar.Is_NaN (Zero.Mean), "evaluation count");
      Close (R.Mean, 2.5);
      Close (R.Std_Dev, Scalar.Sqrt (5.0 / 3.0));
      Assert (R.Low = 1.0 and then R.High = 4.0, "nearest rank");
   end Exact_Summary;
   procedure Run is
   begin
      Identities;
      Matrix_Cases;
      Invalid_Inputs;
      Linear_MC;
      Exponential_MC;
      Degenerate_MC;
      Exact_Summary;
   end Run;
end Propagation_Checks;
