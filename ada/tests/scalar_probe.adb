with Scalar_Operations;
with Ada.Text_IO;
with Ricemath_Uncertain.Long_Float_Types;

--  Floating-point replay uses native math and cannot be proved in SPARK.

procedure Scalar_Probe with SPARK_Mode => Off is
   package H renames Ricemath_Uncertain.Long_Float_Types.Scalar;
   package IO is new Ada.Text_IO.Float_IO (Long_Float);
   function Read_Real return Long_Float;
   function Read_Real return Long_Float is
      Text : constant String := Ada.Text_IO.Get_Line;
   begin
      return
        (if Text = "NaN"
         then H.NaN
         elsif Text = "Inf"
         then H.Infinity
         elsif Text = "-Inf"
         then -H.Infinity
         else Long_Float'Value (Text));
   end Read_Real;
begin
   while not Ada.Text_IO.End_Of_File loop
      declare
         Op : constant String := Ada.Text_IO.Get_Line;
         X  : constant Long_Float := Read_Real;
         Y  : constant Long_Float := Read_Real;
      begin
         declare
            Value : constant Long_Float :=
              Scalar_Operations.Evaluate (Op, X, Y);
         begin
            if H.Is_NaN (Value) then
               Ada.Text_IO.Put ("nan");
            elsif Value = H.Infinity then
               Ada.Text_IO.Put ("inf");
            elsif Value = -H.Infinity then
               Ada.Text_IO.Put ("-inf");
            else
               IO.Put (Value, Fore => 1, Aft => 17, Exp => 3);
            end if;
         end;
         Ada.Text_IO.New_Line;
      end;
   end loop;
end Scalar_Probe;
