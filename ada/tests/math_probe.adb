with Ada.Text_IO;
with Math_Operations;
--  Native floating-point replay cannot be proved in SPARK.

procedure Math_Probe with SPARK_Mode => Off is
   package Wide is new Math_Operations (Long_Float);
   package Narrow is new Math_Operations (Float);
begin
   while not Ada.Text_IO.End_Of_File loop
      declare
         Precision : constant String := Ada.Text_IO.Get_Line;
      begin
         if Precision = "32" then
            Narrow.Run;
         else
            Wide.Run;
         end if;
      end;
   end loop;
end Math_Probe;
