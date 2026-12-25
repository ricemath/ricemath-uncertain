with Ada.Text_IO;
with Interfaces;
with Ricemath_Uncertain.Long_Float_Types;
with Ricemath_Uncertain.Numbers.Line_Scatter;

--  Streams line fits for the replay of the reference files; native
--  floating-point arithmetic cannot be proved in SPARK.

procedure Scatter_Probe with SPARK_Mode => Off is
   package N renames Ricemath_Uncertain.Long_Float_Types;
   package S is new N.Line_Scatter;
   package IO is new Ada.Text_IO.Float_IO (Long_Float);
   subtype Real_Array is N.Real_Array;

   function Read_Int return Integer;
   function Read_Int return Integer is
      V : Long_Float;
   begin
      IO.Get (V);
      return Integer (V);
   end Read_Int;

   function Read_Array (Count : Natural) return Real_Array;
   function Read_Array (Count : Natural) return Real_Array is
      R : Real_Array (0 .. Count - 1);
   begin
      for E of R loop
         IO.Get (E);
      end loop;
      return R;
   end Read_Array;

   procedure Put (V : Long_Float);
   procedure Put (V : Long_Float) is
   begin
      Ada.Text_IO.Put (" ");
      IO.Put (V, Fore => 1, Aft => 17, Exp => 3);
   end Put;

   procedure Put_All (V : Real_Array);
   procedure Put_All (V : Real_Array) is
   begin
      for E of V loop
         Put (E);
      end loop;
   end Put_All;

   procedure Put_Error (E : S.Fit_Error);
   procedure Put_Error (E : S.Fit_Error) is
   begin
      Ada.Text_IO.Put ("err" & Integer'Image (S.Fit_Error'Pos (E)));
   end Put_Error;

   procedure Put_Line_Result (R : S.Line_Result; Cmd : Integer);
   procedure Put_Line_Result (R : S.Line_Result; Cmd : Integer) is
   begin
      if not R.Success then
         Put_Error (R.Error);
         return;
      end if;
      Ada.Text_IO.Put ("ok");
      Put_All (R.Params);
      Put_All (R.Cov);
      case Cmd is
         when 1 .. 4 =>
            Put (R.Mean_X);
            Put (R.Mean_Y);
            Put (R.Intrinsic_Variance);

         when 5 | 9  =>
            Put (R.Intrinsic_Sd);
            Put (R.Chi2);
            Put (Long_Float (R.Dof));

         when others =>
            Put (R.Intrinsic_Sd);
            Put (R.Intrinsic_Variance);
            Put (R.Variance_Sd);
            Put (R.Ln_Likelihood);
            Put (if R.Has_Variance_Sd then 1.0 else 0.0);
      end case;
   end Put_Line_Result;

   procedure Put_Real_Result (R : S.Real_Result);
   procedure Put_Real_Result (R : S.Real_Result) is
   begin
      if R.Success then
         Ada.Text_IO.Put ("ok");
         Put (R.Value);
      else
         Put_Error (R.Error);
      end if;
   end Put_Real_Result;
begin
   while not Ada.Text_IO.End_Of_File loop
      declare
         Cmd : constant Integer := Read_Int;
         X   : constant Real_Array := Read_Array (Read_Int);
         Y   : constant Real_Array := Read_Array (Read_Int);
         Sx  : constant Real_Array := Read_Array (Read_Int);
         Sy  : constant Real_Array := Read_Array (Read_Int);
         Rho : constant Real_Array := Read_Array (Read_Int);
         Cnt : constant Integer := X'Length;
         Ex  : constant Real_Array := Read_Array (Read_Int);
      begin
         case Cmd is
            when 1 .. 4 =>
               Put_Line_Result
                 (S.Fit_Line_Bces
                    (X, Y, Sx, Sy, Rho, S.Bces_Line'Val (Cmd - 1)),
                  Cmd);

            when 5      =>
               Put_Line_Result (S.Fit_Line_Scatter (X, Y, Sx, Sy, Rho), Cmd);

            when 6      =>
               Put_Line_Result
                 (S.Fit_Line_Scatter_Ml (X, Y, Sx, Sy, Rho), Cmd);

            when 7      =>
               Put_Real_Result
                 (S.Line_Chi2 (X, Y, Sx, Sy, Rho, Ex (0 .. 1), Ex (2)));

            when 8      =>
               Put_Real_Result
                 (S.Line_Ln_Likelihood
                    (X, Y, Sx, Sy, Rho, Ex (0 .. 1), Ex (2)));

            when 9      =>
               Put_Line_Result
                 (S.Line_Scatter_At_Chi2 (X, Y, Sx, Sy, Rho, Ex (0)), Cmd);

            when others =>
               --  Extras: components, burn-in, samples, thin, seed, flags.
               declare
                  Flags : S.Bool_Array (0 .. Cnt - 1);
                  Opt   : constant S.Bayes_Options :=
                    (Components => Integer (Ex (0)),
                     Burn_In    => Integer (Ex (1)),
                     Samples    => Integer (Ex (2)),
                     Thin       => Integer (Ex (3)),
                     Seed       => Interfaces.Unsigned_64 (Ex (4)));
               begin
                  for I in Flags'Range loop
                     Flags (I) := Ex (5 + I) /= 0.0;
                  end loop;
                  declare
                     R : constant S.Bayes_Result :=
                       S.Fit_Line_Bayes (X, Y, Sx, Sy, Rho, Flags, Opt);
                  begin
                     if R.Success then
                        Ada.Text_IO.Put ("ok");
                        Put_All (R.Params);
                        Put_All (R.Cov);
                        Put (R.Scatter_Mean);
                        Put (R.Scatter_Sd);
                        Put (Long_Float (R.Samples));
                        Put_All (R.Chain);
                     else
                        Put_Error (R.Error);
                     end if;
                  end;
               end;
         end case;
         Ada.Text_IO.New_Line;
      end;
   end loop;
end Scatter_Probe;
