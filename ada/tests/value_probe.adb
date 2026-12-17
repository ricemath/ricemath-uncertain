with Ada.Text_IO;
with Ricemath_Uncertain.Numbers;

--  Native floating-point replay cannot be proved in SPARK.

procedure Value_Probe with SPARK_Mode => Off is
   generic
      type Real is digits <>;
   procedure Replay;
   procedure Replay is
      package N is new Ricemath_Uncertain.Numbers (Real);
      use N;
      package IO is new Ada.Text_IO.Float_IO (Real);
      function Read_Real return Real;
      function Read_Real return Real is
         S : constant String := Ada.Text_IO.Get_Line;
      begin
         if S = "NaN" then
            return Scalar.NaN;
         elsif S = "Inf" then
            return Scalar.Infinity;
         elsif S = "-Inf" then
            return -Scalar.Infinity;
         else
            return Real'Value (S);
         end if;
      end Read_Real;
      procedure Put (X : Real);
      procedure Put (X : Real) is
      begin
         IO.Put (X, Fore => 1, Aft => 17, Exp => 3);
         Ada.Text_IO.Put (" ");
      end Put;
      Count         : constant Natural := Natural'Value (Ada.Text_IO.Get_Line);
      Means         : Real_Array (1 .. Count);
      Cov           : Matrix (1 .. Count, 1 .. Count);
      Inputs, Stack : Value_Vectors.Vector;
      function Pop return Uncertain;
      function Pop return Uncertain is
         X : constant Uncertain := Stack.Last_Element;
      begin
         Stack.Delete_Last;
         return X;
      end Pop;
   begin
      for X of Means loop
         X := Read_Real;
      end loop;
      for X of Cov loop
         X := Read_Real;
      end loop;
      declare
         R : constant Values_Result := Correlated_Values (Means, Cov);
      begin
         if not R.Success then
            Ada.Text_IO.Put_Line
              (Ricemath_Uncertain.Error_Kind'Image (R.Failure.Kind));
            return;
         end if;
         Inputs := R.Value;
      end;
      loop
         declare
            Op : constant String := Ada.Text_IO.Get_Line;
         begin
            if Op = "end" then
               exit;
            elsif Op = "input" then
               Stack.Append (Inputs (Natural'Value (Ada.Text_IO.Get_Line)));
            elsif Op = "constant" then
               Stack.Append (Exact (Read_Real));
            else
               declare
                  B : constant Uncertain := Pop;
               begin
                  if Op = "add" then
                     Stack.Append (Pop + B);
                  elsif Op = "sub" then
                     Stack.Append (Pop - B);
                  elsif Op = "mul" then
                     Stack.Append (Pop * B);
                  elsif Op = "div" then
                     Stack.Append (Pop / B);
                  elsif Op = "pow" then
                     Stack.Append (Pow (Pop, B));
                  elsif Op = "atan2" then
                     Stack.Append (Atan2 (Pop, B));
                  elsif Op = "hypot" then
                     Stack.Append (Hypot (Pop, B));
                  elsif Op = "powf" then
                     Stack.Append (Powf (Pop, Nominal (B)));
                  elsif Op = "powi" then
                     Stack.Append (Powi (Pop, Integer (Nominal (B))));
                  elsif Op = "log" then
                     Stack.Append (Log (Pop, Nominal (B)));
                  else
                     Stack.Append (Apply (Unary_Operation'Value (Op), B));
                  end if;
               end;
            end if;
         end;
      end loop;
      declare
         X : constant Uncertain := Pop;
      begin
         Put (Nominal (X));
         Put (Std_Dev (X));
         Put (Variance (X));
         for Y of Inputs loop
            Put (Covariance (X, Y));
         end loop;
         Ada.Text_IO.New_Line;
      end;
   end Replay;
   procedure Wide is new Replay (Long_Float);
   procedure Narrow is new Replay (Float);
begin
   while not Ada.Text_IO.End_Of_File loop
      if Ada.Text_IO.Get_Line = "32" then
         Narrow;
      else
         Wide;
      end if;
   end loop;
end Value_Probe;
