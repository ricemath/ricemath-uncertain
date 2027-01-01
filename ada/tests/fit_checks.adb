with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Containers.Vectors;
with Ada.Strings.Fixed;
with Ada.Strings.Hash;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Uncertain.Long_Float_Types;
with Ricemath_Uncertain.Numbers.Fit;

--  Native floating-point validation cannot be proved in SPARK.

package body Fit_Checks
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   package N renames Ricemath_Uncertain.Long_Float_Types;
   package F is new N.Fit;
   use type F.Fit_Error;
   subtype Real_Array is N.Real_Array;

   package Num_Vectors is new Ada.Containers.Vectors (Natural, Long_Float);
   package Lists is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String,
        Num_Vectors.Vector,
        Ada.Strings.Hash,
        "=",
        Num_Vectors."=");
   package Texts is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String,
        String,
        Ada.Strings.Hash,
        "=");

   --  The text between the first pair of quotes of S after position From.
   function Quoted (S : String) return String;
   function Quoted (S : String) return String is
      A : constant Natural := Ada.Strings.Fixed.Index (S, """");
   begin
      if A = 0 then
         return "";
      end if;
      declare
         B : constant Natural :=
           Ada.Strings.Fixed.Index (S (A + 1 .. S'Last), """");
      begin
         return S (A + 1 .. B - 1);
      end;
   end Quoted;

   function Arr (L : Lists.Map; Key : String) return Real_Array;
   function Arr (L : Lists.Map; Key : String) return Real_Array is
   begin
      if not L.Contains (Key) then
         return Real_Array'(1 .. 0 => 0.0);
      end if;
      declare
         V : constant Num_Vectors.Vector := L (Key);
         R : Real_Array (0 .. Natural (V.Length) - 1);
      begin
         for I in R'Range loop
            R (I) := V (I);
         end loop;
         return R;
      end;
   end Arr;

   --  Largest difference scaled by the largest entry of Want.
   function Rel (Got : Real_Array; Want : Real_Array) return Long_Float;
   function Rel (Got : Real_Array; Want : Real_Array) return Long_Float is
      Scale : Long_Float := 0.0;
      Worst : Long_Float := 0.0;
   begin
      Assert (Got'Length = Want'Length, "length differs");
      for E of Want loop
         Scale := Long_Float'Max (Scale, abs E);
      end loop;
      for I in 0 .. Want'Length - 1 loop
         Worst :=
           Long_Float'Max
             (Worst,
              abs (Got (Got'First + I) - Want (Want'First + I)) / Scale);
      end loop;
      return Worst;
   end Rel;

   Tolerance : Long_Float := 0.0;

   function Run
     (L : Lists.Map; T : Texts.Map; P : Positive) return F.Fit_Result;
   function Run
     (L : Lists.Map; T : Texts.Map; P : Positive) return F.Fit_Result
   is
      Kind : constant String := T ("kind");
      X    : constant Real_Array := Arr (L, "x");
      Y    : constant Real_Array := Arr (L, "y");
      Sy   : constant Real_Array := Arr (L, "sy");
   begin
      if Kind = "york" then
         return F.Fit_Line_York (X, Y, Arr (L, "sx"), Sy, Arr (L, "rho"));
      elsif Kind = "polynomial" then
         return F.Fit_Polynomial (X, Y, Sy, Natural'Value (T ("degree")));
      elsif Kind = "linear_model" then
         return F.Fit_Linear_Model (Arr (L, "design"), P, Y, Sy);
      elsif Kind = "gls" then
         return F.Fit_Gls (Arr (L, "design"), P, Y, Arr (L, "covy"));
      end if;
      Assert (Kind = "weighted_line", "unknown kind " & Kind);
      return F.Fit_Line_Weighted (X, Y, Sy);
   end Run;

   procedure Check_Case (L : Lists.Map; T : Texts.Map);
   procedure Check_Case (L : Lists.Map; T : Texts.Map) is
      Name   : constant String := T ("name");
      Want_P : constant Real_Array := Arr (L, "params");
      R      : constant F.Fit_Result := Run (L, T, Want_P'Length);
   begin
      Assert (R.Success, Name & ": fit failed");
      Assert (R.Dof = Natural'Value (T ("dof")), Name & ": dof differs");
      Assert (Rel (R.Params, Want_P) <= Tolerance, Name & ": params differ");
      Assert
        (Rel (R.Cov, Arr (L, "cov")) <= Tolerance, Name & ": cov differs");
      Assert
        (Rel ([R.Chi2], [Long_Float'Value (T ("chi2"))]) <= Tolerance,
         Name & ": chi2 differs");
   end Check_Case;

   procedure Replay_Fixture (T : in out Test) is
      pragma Unreferenced (T);
      File   : Ada.Text_IO.File_Type;
      Lis    : Lists.Map;
      Tex    : Texts.Map;
      Key    : String (1 .. 16);
      Key_L  : Natural := 0;
      Count  : Natural := 0;
      Active : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/fixtures/fit.json");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Pos  : constant Natural := Ada.Strings.Fixed.Index (Line, """: ");
            Rest : constant String :=
              (if Pos = 0 then "" else Line (Pos + 3 .. Line'Last));
         begin
            if Ada.Strings.Fixed.Index (Line, """tolerance_rel"": ") /= 0 then
               Tolerance :=
                 Long_Float'Value (Rest (Rest'First .. Rest'Last - 1));
            elsif Pos /= 0 and then Line (Line'First + 3) = '"' then
               --  A key of a case at three spaces of indent.
               declare
                  K : constant String := Quoted (Line);
               begin
                  if K = "name" then
                     if Active then
                        Check_Case (Lis, Tex);
                        Count := Count + 1;
                        Lis.Clear;
                        Tex.Clear;
                     end if;
                     Active := True;
                  end if;
                  Key_L := K'Length;
                  Key (1 .. Key_L) := K;
                  if Rest = "[" then
                     Lis.Include (K, Num_Vectors.Empty_Vector);
                  else
                     declare
                        V : constant String :=
                          (if Rest (Rest'Last) = ','
                           then Rest (Rest'First .. Rest'Last - 1)
                           else Rest);
                     begin
                        Tex.Include
                          (K, (if V (V'First) = '"' then Quoted (V) else V));
                     end;
                  end if;
               end;
            elsif Active
              and then Line'Length > 4
              and then Line (Line'First + 4) = '"'
            then
               Lis (Key (1 .. Key_L)).Append
                 (Long_Float'Value (Quoted (Line)));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Active then
         Check_Case (Lis, Tex);
         Count := Count + 1;
      end if;
      Assert (Tolerance > 0.0 and then Tolerance < 1.0, "bad tolerance");
      Assert (Count = 7, "case count differs");
   end Replay_Fixture;

   procedure Invalid_Input (T : in out Test) is
      pragma Unreferenced (T);
      X          : constant Real_Array := [0.0, 1.0, 2.0];
      Y          : constant Real_Array := [1.0, 3.0, 5.1];
      Sy         : constant Real_Array := [0.1, 0.1, 0.1];
      Zero_Sigma : constant F.Fit_Result :=
        F.Fit_Line_Weighted (X, Y, [0.1, 0.0, 0.1]);
      Short      : constant F.Fit_Result :=
        F.Fit_Line_Weighted (X, Y (0 .. 1), Sy);
      No_Dof     : constant F.Fit_Result :=
        F.Fit_Polynomial (X, Y, Sy, 2, Scale_By_Reduced_Chi2 => True);
      Bad_Rho    : constant F.Fit_Result :=
        F.Fit_Line_York (X, Y, Sy, Sy, [0.0, 1.0, 0.0]);
      Not_Pd     : constant F.Fit_Result :=
        F.Fit_Gls
          ([1.0, 1.0, 1.0, 0.0, 1.0, 2.0],
           2,
           Y,
           [1.0, 2.0, 0.0, 2.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
   begin
      --  Given invalid input, when fitting, then each error kind is named.
      Assert
        (not Zero_Sigma.Success
         and then Zero_Sigma.Error = F.Invalid_Uncertainty,
         "zero sigma");
      Assert
        (not Short.Success and then Short.Error = F.Dimension_Mismatch,
         "length");
      Assert
        (not No_Dof.Success and then No_Dof.Error = F.No_Degrees_Of_Freedom,
         "dof");
      Assert
        (not Bad_Rho.Success and then Bad_Rho.Error = F.Invalid_Uncertainty,
         "rho");
      Assert
        (not Not_Pd.Success and then Not_Pd.Error = F.Not_Positive_Definite,
         "not positive definite");
   end Invalid_Input;

   procedure Overflowing_Prediction (T : in out Test) is
      pragma Unreferenced (T);
      P : constant F.Prediction :=
        F.Line_Predict ([0.0, 1.0], [0.0, 0.0, 0.0, 1.0], 1.0E200);
   begin
      Assert
        (P.Std_Dev > 0.9E200 and then P.Std_Dev < 1.1E200,
         "overflowing variance with zero covariance terms");
   end Overflowing_Prediction;
end Fit_Checks;
