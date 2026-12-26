with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Fixed;
with Ada.Strings.Hash;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Uncertain.Long_Float_Types;
with Ricemath_Uncertain.Numbers.Ratio;

--  Native floating-point validation cannot be proved in SPARK.

package body Ratio_Checks
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   package N renames Ricemath_Uncertain.Long_Float_Types;
   package F is new N.Ratio;
   use N;
   use type F.Ratio_Interval;
   use type F.Ratio_Kind;
   use type F.Ratio_Error;

   package Texts is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String,
        String,
        Ada.Strings.Hash,
        "=");

   --  The text between the first pair of quotes of S.
   function Quoted (S : String) return String;
   function Quoted (S : String) return String is
      A : constant Natural := Ada.Strings.Fixed.Index (S, """");
      B : constant Natural :=
        (if A = 0
         then 0
         else Ada.Strings.Fixed.Index (S (A + 1 .. S'Last), """"));
   begin
      return (if B = 0 then "" else S (A + 1 .. B - 1));
   end Quoted;

   function Num (T : Texts.Map; Key : String) return Long_Float
   is (Long_Float'Value (T (Key)));

   Tolerance : Long_Float := 0.0;
   Count     : Natural := 0;

   function Kind_Of (Name : String) return F.Ratio_Kind
   is (if Name = "Bounded"
       then F.Bounded
       elsif Name = "Outside"
       then F.Outside
       elsif Name = "AtMost"
       then F.At_Most
       elsif Name = "AtLeast"
       then F.At_Least
       else F.Unlimited);

   procedure Close (Got : Long_Float; Want, Scale : String; What : String);
   procedure Close (Got : Long_Float; Want, Scale : String; What : String) is
      W : constant Long_Float := Long_Float'Value (Want);
   begin
      Assert
        (abs (Got - W) <= Tolerance * Long_Float'Value (Scale),
         What & ": differs from the reference");
   end Close;

   --  Given one oracle row, when it is replayed, then kind and limits agree.
   procedure Check_Case (T : Texts.Map);
   procedure Check_Case (T : Texts.Map) is
      Name : constant String := T ("name");
      R    : constant F.Ratio_Result :=
        F.Ratio_Interval_Call
          (Num (T, "a"),
           Num (T, "u_a"),
           Num (T, "b"),
           Num (T, "u_b"),
           Num (T, "correlation"),
           Num (T, "k"));
   begin
      Count := Count + 1;
      Assert (R.Success, Name & ": call failed");
      Assert (R.Value.Kind = Kind_Of (T ("kind")), Name & ": kind differs");
      case R.Value.Kind is
         when F.Bounded   =>
            declare
               Scale : constant String :=
                 Long_Float'Image
                   (Long_Float'Max
                      (abs Num (T, "lower"), abs Num (T, "upper")));
            begin
               Close (R.Value.Lower, T ("lower"), Scale, Name & " lower");
               Close (R.Value.Upper, T ("upper"), Scale, Name & " upper");
            end;

         when F.Outside   =>
            declare
               Scale : constant String :=
                 Long_Float'Image
                   (Long_Float'Max
                      (abs Num (T, "at_most"), abs Num (T, "at_least")));
            begin
               Close
                 (R.Value.Outside_At_Most,
                  T ("at_most"),
                  Scale,
                  Name & " at_most");
               Close
                 (R.Value.Outside_At_Least,
                  T ("at_least"),
                  Scale,
                  Name & " at_least");
            end;

         when F.At_Most   =>
            Close
              (R.Value.Only_At_Most,
               T ("x"),
               Long_Float'Image (abs Num (T, "x")),
               Name & " x");

         when F.At_Least  =>
            Close
              (R.Value.Only_At_Least,
               T ("x"),
               Long_Float'Image (abs Num (T, "x")),
               Name & " x");

         when F.Unlimited =>
            null;
      end case;
   end Check_Case;

   procedure Replay_Fixture (T : in out Test) is
      pragma Unreferenced (T);
      File   : Ada.Text_IO.File_Type;
      Tex    : Texts.Map;
      Active : Boolean := False;
   begin
      Count := 0;
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/fixtures/ratio.json");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Pos  : constant Natural := Ada.Strings.Fixed.Index (Line, """: ");
            Rest : constant String :=
              (if Pos = 0 then "" else Line (Pos + 3 .. Line'Last));
         begin
            if Ada.Strings.Fixed.Index (Line, """tolerance_rel_f64"": ") /= 0
            then
               Tolerance :=
                 Long_Float'Value (Rest (Rest'First .. Rest'Last - 1));
            elsif Pos /= 0
              and then Line'Length > 4
              and then Line (Line'First + 3) = '"'
            then
               --  A key of a case at three spaces of indent.
               declare
                  K : constant String := Quoted (Line);
                  V : constant String :=
                    (if Rest (Rest'Last) = ','
                     then Rest (Rest'First .. Rest'Last - 1)
                     else Rest);
               begin
                  if K = "name" then
                     if Active then
                        Check_Case (Tex);
                        Tex.Clear;
                     end if;
                     Active := True;
                  end if;
                  Tex.Include
                    (K, (if V (V'First) = '"' then Quoted (V) else V));
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Active then
         Check_Case (Tex);
      end if;
      Assert (Tolerance > 0.0 and then Tolerance < 1.0, "bad tolerance");
      Assert (Count = 413, "case count differs");
   end Replay_Fixture;

   --  A read of an absent limit must fail: the component does not exist.
   function Reads_Bounded_Limit (R : F.Ratio_Interval) return Boolean;
   function Reads_Bounded_Limit (R : F.Ratio_Interval) return Boolean is
   begin
      declare
         Low : constant Long_Float := R.Lower;
      begin
         return Low = Low;
      end;
   exception
      when Constraint_Error =>
         return False;
   end Reads_Bounded_Limit;

   procedure Absent_Limits (T : in out Test) is
      pragma Unreferenced (T);
      Out_R : constant F.Ratio_Result :=
        F.Ratio_Interval_Call (10.0, 0.1, 1.0, 1.0, 0.0, 1.96);
      Un_R  : constant F.Ratio_Result :=
        F.Ratio_Interval_Call (1.0, 1.0, 0.0, 1.0, 0.0, 5.0);
      Bound : constant F.Ratio_Result :=
        F.Ratio_Interval_Call (10.0, 0.5, 4.0, 0.8, 0.0, 1.96);
   begin
      --  Given Outside or Unlimited, when read, then the kind is visible and
      --  no bounded limit exists.
      Assert
        (Out_R.Success and then Out_R.Value.Kind = F.Outside, "outside kind");
      Assert
        (Out_R.Value.Outside_At_Most < Out_R.Value.Outside_At_Least,
         "outside limits");
      Assert (not Reads_Bounded_Limit (Out_R.Value), "outside has no lower");
      Assert
        (Un_R.Success and then Un_R.Value.Kind = F.Unlimited,
         "unlimited kind");
      Assert (not Reads_Bounded_Limit (Un_R.Value), "unlimited has no lower");
      Assert
        (Bound.Success
         and then Bound.Value.Kind = F.Bounded
         and then Reads_Bounded_Limit (Bound.Value),
         "bounded has a lower");
   end Absent_Limits;

   procedure Invalid_Input (T : in out Test) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := N.Scalar.NaN;
      function Err (A, Ua, B, Ub, C, K : Long_Float) return F.Ratio_Result
      is (F.Ratio_Interval_Call (A, Ua, B, Ub, C, K));
   begin
      Assert (Err (Nan, 1.0, 1.0, 1.0, 0.0, 2.0).Error = F.Non_Finite, "nan");
      Assert
        (Err (1.0, -1.0, 1.0, 1.0, 0.0, 2.0).Error = F.Negative_Std_Dev,
         "negative sd");
      Assert
        (Err (1.0, 1.0, 1.0, 1.0, 1.5, 2.0).Error = F.Invalid_Correlation,
         "correlation");
      Assert
        (Err (1.0, 1.0, 1.0, 1.0, 0.0, 0.0).Error = F.Invalid_Factor,
         "factor");
      Assert
        (Err (1.0, 1.0, 0.0, 0.0, 0.0, 2.0).Error = F.Zero_Denominator,
         "zero denominator");
   end Invalid_Input;

   --  Given two values with a shared input, when the ratio interval is
   --  called on them, then the covariance gives the correlation.
   procedure Shared_Input (T : in out Test) is
      pragma Unreferenced (T);
      X      : constant N.Input_Result := N.New_Input (10.0, 0.5);
      Y      : constant N.Input_Result := N.New_Input (3.0, 0.4);
      A      : constant N.Uncertain := X.Value * 2.0;
      B      : constant N.Uncertain := X.Value + Y.Value;
      Ua     : constant Long_Float := N.Std_Dev (A);
      Ub     : constant Long_Float := N.Std_Dev (B);
      C      : constant Long_Float := N.Covariance (A, B) / Ua / Ub;
      Shared : constant F.Ratio_Result := F.Ratio_Interval_Of (A, B, 1.96);
      Want   : constant F.Ratio_Result :=
        F.Ratio_Interval_Call (N.Nominal (A), Ua, N.Nominal (B), Ub, C, 1.96);
      Plain  : constant F.Ratio_Result :=
        F.Ratio_Interval_Call
          (N.Nominal (A), Ua, N.Nominal (B), Ub, 0.0, 1.96);
      Same   : constant F.Ratio_Result :=
        F.Ratio_Interval_Of (X.Value, X.Value, 1.96);
   begin
      Assert (X.Success and then Y.Success, "inputs");
      Assert (Shared.Success and then Want.Success, "calls");
      Assert (C > 0.0, "shared input correlates");
      Assert (Shared.Value = Want.Value, "shared result is the oracle call");
      Assert (Shared.Value /= Plain.Value, "correlation changes the limits");
      Assert
        (Same.Success
         and then Same.Value.Kind = F.Bounded
         and then Same.Value.Lower = 1.0
         and then Same.Value.Upper = 1.0,
         "x / x");
   end Shared_Input;
end Ratio_Checks;
