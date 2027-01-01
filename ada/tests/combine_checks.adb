with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Containers.Vectors;
with Ada.Strings.Fixed;
with Ada.Strings.Hash;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Uncertain.Long_Float_Types;
with Ricemath_Uncertain.Numbers.Combine;

--  Native floating-point validation cannot be proved in SPARK.

package body Combine_Checks
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   package N renames Ricemath_Uncertain.Long_Float_Types;
   package F is new N.Combine;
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

   --  The reference 0 must come out within the tolerance in absolute terms.
   Tolerance : Long_Float := 0.0;

   procedure Close (Got, Want : Long_Float; What : String);
   procedure Close (Got, Want : Long_Float; What : String) is
   begin
      Assert
        ((if Want = 0.0
          then abs Got <= Tolerance
          else abs (Got - Want) <= Tolerance * abs Want),
         What & ": differs from the reference");
   end Close;

   procedure Close_Array (Got, Want : Real_Array; What : String);
   procedure Close_Array (Got, Want : Real_Array; What : String) is
   begin
      Assert (Got'Length = Want'Length, What & ": length differs");
      for I in 0 .. Want'Length - 1 loop
         Close (Got (Got'First + I), Want (Want'First + I), What);
      end loop;
   end Close_Array;

   Plain_Count : Natural := 0;
   Corr_Count  : Natural := 0;

   procedure Check_Case (L : Lists.Map; T : Texts.Map);
   procedure Check_Case (L : Lists.Map; T : Texts.Map) is
      Name  : constant String := T ("name");
      X     : constant Real_Array := Arr (L, "x");
      Plain : constant Boolean := T ("kind") = "plain";
      R     : constant F.Combine_Result :=
        (if Plain
         then F.Weighted_Mean (X, Arr (L, "u"))
         else F.Weighted_Mean_Correlated (X, Arr (L, "cov")));
   begin
      Assert (R.Success, Name & ": combination failed");
      Close (R.Stats.Mean, Long_Float'Value (T ("mean")), Name & " mean");
      Close
        (R.Stats.U_Internal,
         Long_Float'Value (T ("u_internal")),
         Name & " u_internal");
      Close (R.Stats.Chi2, Long_Float'Value (T ("chi2")), Name & " chi2");
      Assert (R.Stats.Dof = Natural'Value (T ("dof")), Name & ": dof");
      Close
        (R.Stats.Birge_Ratio,
         Long_Float'Value (T ("birge_ratio")),
         Name & " birge");
      Close
        (R.Stats.U_External,
         Long_Float'Value (T ("u_external")),
         Name & " u_external");
      if Plain then
         Plain_Count := Plain_Count + 1;
         declare
            U : constant Real_Array := Arr (L, "u");
            S : constant F.Combine_Result := F.Weighted_Mean_Scaled (X, U);
            W : constant F.Weights_Result := F.Weights_Of_Mean (U);
         begin
            Assert (S.Success and then W.Success, Name & ": plain forms");
            Close
              (S.Stats.U_External,
               Long_Float'Value (T ("u_scaled")),
               Name & " u_scaled");
            Close_Array (W.Weights, Arr (L, "weights"), Name & " weights");
         end;
      else
         Corr_Count := Corr_Count + 1;
      end if;
   end Check_Case;

   procedure Replay_Fixture (T : in out Test) is
      pragma Unreferenced (T);
      File   : Ada.Text_IO.File_Type;
      Lis    : Lists.Map;
      Tex    : Texts.Map;
      Key    : String (1 .. 16);
      Key_L  : Natural := 0;
      Active : Boolean := False;
   begin
      Plain_Count := 0;
      Corr_Count := 0;
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/fixtures/combine.json");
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
      end if;
      Assert (Tolerance > 0.0 and then Tolerance < 1.0, "bad tolerance");
      Assert (Plain_Count = 40 and then Corr_Count = 20, "case count differs");
   end Replay_Fixture;

   procedure Invalid_Input (T : in out Test) is
      pragma Unreferenced (T);
      use type F.Combine_Error;
      Empty   : constant Real_Array (1 .. 0) := [others => 0.0];
      Empty_R : constant F.Combine_Result := F.Weighted_Mean (Empty, Empty);
      Short   : constant F.Combine_Result :=
        F.Weighted_Mean ([1.0], [1.0, 2.0]);
      Zero_U  : constant F.Combine_Result :=
        F.Weighted_Mean ([1.0, 2.0], [1.0, 0.0]);
      Nan     : constant F.Combine_Result :=
        F.Weighted_Mean_Scaled ([1.0, N.Scalar.Infinity], [1.0, 1.0]);
      Full    : constant F.Combine_Result :=
        F.Weighted_Mean_Correlated ([1.0, 1.0], [1.0, 1.0, 1.0, 1.0]);
      Wrong   : constant F.Combine_Result :=
        F.Weighted_Mean_Correlated ([1.0, 2.0], [1.0]);
      Bad_W   : constant F.Weights_Result := F.Weights_Of_Mean ([1.0, -1.0]);
      Bad_A   : constant F.Agree_Result :=
        F.Agrees_Within (1.0, 0.0, 1.0, 1.0, 0.0, 1.0);
      Bad_R   : constant F.Agree_Result :=
        F.Agrees_Within (1.0, 1.0, 1.0, 1.0, 1.5, 1.0);
      Bad_K   : constant F.Agree_Result :=
        F.Agrees_Within (1.0, 1.0, 1.0, 1.0, 0.0, -1.0);
   begin
      --  Given invalid input, when combining, then each error kind is named.
      Assert (not Empty_R.Success and then Empty_R.Error = F.Empty, "empty");
      Assert
        (not Short.Success and then Short.Error = F.Dimension_Mismatch,
         "length");
      Assert
        (not Zero_U.Success and then Zero_U.Error = F.Invalid_Uncertainty,
         "zero u");
      Assert (not Nan.Success and then Nan.Error = F.Non_Finite, "nan");
      Assert
        (not Full.Success and then Full.Error = F.Not_Positive_Definite,
         "full correlation");
      Assert
        (not Wrong.Success and then Wrong.Error = F.Dimension_Mismatch,
         "covariance size");
      Assert
        (not Bad_W.Success and then Bad_W.Error = F.Invalid_Uncertainty,
         "weights");
      Assert
        (not Bad_A.Success and then Bad_A.Error = F.Invalid_Uncertainty,
         "agrees u");
      Assert
        (not Bad_R.Success and then Bad_R.Error = F.Invalid_Uncertainty,
         "agrees correlation");
      Assert
        (not Bad_K.Success and then Bad_K.Error = F.Invalid_Uncertainty,
         "agrees k");
   end Invalid_Input;

   procedure Agreement_And_Mean_Of (T : in out Test) is
      pragma Unreferenced (T);
      use type F.Combine_Error;
      function Agrees (A, Ua, B, Ub, R, K : Long_Float) return Boolean
      is (F.Agrees_Within (A, Ua, B, Ub, R, K).Agrees);
      Values : N.Value_Vectors.Vector;
      A      : constant N.Input_Result := N.New_Input (10.0, 1.0);
      B      : constant N.Input_Result := N.New_Input (12.0, 2.0);
   begin
      Assert (Agrees (10.0, 1.0, 12.0, 1.0, 0.0, 2.0), "within 2");
      Assert (not Agrees (10.0, 1.0, 12.0, 1.0, 0.0, 1.0), "not within 1");
      Assert
        (not Agrees (0.0, 1.0E200, 1.0E200, 1.0E200, -0.5, 0.5),
         "overflowing correlated spread below 0.5 sigma");
      Assert
        (Agrees (0.0, 1.0E200, 1.0E200, 1.0E200, -0.5, 1.0),
         "overflowing correlated spread within 1 sigma");
      Assert (not Agrees (10.0, 1.0, 10.5, 1.0, 0.9, 1.0), "correlated");
      Assert (Agrees (10.0, 1.0, 10.5, 1.0, 0.0, 1.0), "uncorrelated");
      Values.Append (A.Value);
      Values.Append (B.Value);
      declare
         M : constant F.Mean_Of_Result := F.Weighted_Mean_Of (Values);
      begin
         Assert (M.Success, "mean of two values");
         Close (N.Nominal (M.Mean (0)), 10.4, "nominal of the mean");
         Close (N.Std_Dev (M.Mean (0)), M.Stats.U_Internal, "std dev");
         Assert (N.Correlation (M.Mean (0), A.Value) > 0.0, "kept source");
      end;
      Values.Append (N."+" (A.Value, 1.0));
      declare
         M : constant F.Mean_Of_Result := F.Weighted_Mean_Of (Values);
      begin
         Assert
           (not M.Success and then M.Error = F.Not_Positive_Definite,
            "values from one input");
      end;
      Values.Clear;
      declare
         M : constant F.Mean_Of_Result := F.Weighted_Mean_Of (Values);
      begin
         Assert (not M.Success and then M.Error = F.Empty, "no input");
      end;
   end Agreement_And_Mean_Of;
end Combine_Checks;
