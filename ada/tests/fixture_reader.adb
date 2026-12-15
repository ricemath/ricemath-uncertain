with Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Fixture_Reader is
   use Ada.Strings.Unbounded;

   Inf : constant Long_Float := Long_Float'Last * Long_Float'Value ("2.0");
   function Image (N : Natural) return String;
   procedure Scan
     (Text : String; Line_No : Natural; Cases : out Natural; Close : Boolean);
   procedure Read_Line_At
     (Path   : String;
      Wanted : Natural;
      Text   : out Unbounded_String;
      Total  : out Natural);
   function Parse (Text : String) return Long_Float;

   function Image (N : Natural) return String is
      Text : constant String := Natural'Image (N);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   procedure Fail (Line_No : Natural; Why : String)
   with No_Return;
   procedure Fail (Line_No : Natural; Why : String) is
   begin
      raise Fixture_Error with "line " & Image (Line_No) & ": " & Why;
   end Fail;

   --  Checks brackets and strings; counts objects at depth 3 in "cases".
   procedure Scan
     (Text : String; Line_No : Natural; Cases : out Natural; Close : Boolean)
   is
      Stack    : String (1 .. 64);
      Depth    : Natural := 0;
      In_Str   : Boolean := False;
      Escape   : Boolean := False;
      In_Cases : Boolean := False;
      I        : Positive := Text'First;
   begin
      Cases := 0;
      while I <= Text'Last loop
         declare
            C : constant Character := Text (I);
         begin
            if In_Str then
               if Escape then
                  Escape := False;
               elsif C = '\' then
                  Escape := True;
               elsif C = '"' then
                  In_Str := False;
               end if;
            elsif C = '"' then
               In_Str := True;
               if Depth = 1
                 and then I + 7 <= Text'Last
                 and then Text (I .. I + 7) = """cases"":"
               then
                  In_Cases := True;
               end if;
            elsif C = '{' or else C = '[' then
               if Depth = Stack'Last then
                  Fail (Line_No, "nesting too deep");
               end if;
               Depth := Depth + 1;
               Stack (Depth) := C;
               if C = '{' and then Depth = 3 and then In_Cases then
                  Cases := Cases + 1;
               end if;
            elsif C = '}' or else C = ']' then
               if Depth = 0
                 or else (C = '}' and then Stack (Depth) /= '{')
                 or else (C = ']' and then Stack (Depth) /= '[')
               then
                  Fail (Line_No, "unbalanced bracket");
               end if;
               if C = ']' and then Depth = 2 then
                  In_Cases := False;
               end if;
               Depth := Depth - 1;
            end if;
         end;
         I := I + 1;
      end loop;
      if In_Str then
         Fail (Line_No, "string not closed");
      elsif Close and then Depth /= 0 then
         Fail (Line_No, "bracket not closed");
      end if;
   end Scan;

   function Is_Jsonl (Path : String) return Boolean
   is (Path'Length > 6 and then Path (Path'Last - 5 .. Path'Last) = ".jsonl");

   procedure Read_Line_At
     (Path   : String;
      Wanted : Natural;
      Text   : out Unbounded_String;
      Total  : out Natural)
   is
      File    : Ada.Text_IO.File_Type;
      Line_No : Natural := 0;
   begin
      Text := Null_Unbounded_String;
      Total := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Dummy : Natural;
         begin
            Line_No := Line_No + 1;
            if Line'Length > 0 then
               Total := Total + 1;
               Scan (Line, Line_No, Dummy, True);
               if Line (Line'First) /= '{' then
                  Fail (Line_No, "row is not an object");
               end if;
               if Total = Wanted then
                  Text := To_Unbounded_String (Line);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   exception
      when Ada.Text_IO.Name_Error =>
         raise Fixture_Error with "cannot open " & Path;
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read_Line_At;

   function Count_Rows (Path : String) return Natural is
      Text  : Unbounded_String;
      Total : Natural;
   begin
      if Is_Jsonl (Path) then
         Read_Line_At (Path, 0, Text, Total);
         if Total = 0 then
            raise Fixture_Error with "line 1: header missing";
         end if;
         return Total - 1;
      end if;
      declare
         File    : Ada.Text_IO.File_Type;
         Count   : Natural := 0;
         Line_No : Natural := 0;
         Cases   : Natural;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         declare
            Body_Text : Unbounded_String;
         begin
            while not Ada.Text_IO.End_Of_File (File) loop
               Append (Body_Text, Ada.Text_IO.Get_Line (File));
               Line_No := Line_No + 1;
            end loop;
            Scan (To_String (Body_Text), Line_No, Cases, True);
            Count := Cases;
         end;
         Ada.Text_IO.Close (File);
         return Count;
      exception
         when Ada.Text_IO.Name_Error =>
            raise Fixture_Error with "cannot open " & Path;
      end;
   end Count_Rows;

   function Header (Path : String) return String is
      Text  : Unbounded_String;
      Total : Natural;
   begin
      Read_Line_At (Path, 1, Text, Total);
      return To_String (Text);
   end Header;

   function Row (Path : String; N : Positive) return String is
      Text  : Unbounded_String;
      Total : Natural;
   begin
      Read_Line_At (Path, N + 1, Text, Total);
      if N + 1 > Total then
         raise Fixture_Error with "line " & Image (N + 1) & ": no such row";
      end if;
      return To_String (Text);
   end Row;

   function Parse (Text : String) return Long_Float is
   begin
      if Text = "nan" or else Text = "NaN" then
         return Inf - Inf;
      elsif Text = "inf" or else Text = "+inf" then
         return Inf;
      elsif Text = "-inf" then
         return -Inf;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Text;
   end Parse;

   function Number (Line, Key : String) return Long_Float is
      Pattern : constant String := """" & Key & """:";
   begin
      for I in Line'First .. Line'Last - Pattern'Length + 1 loop
         if Line (I .. I + Pattern'Length - 1) = Pattern then
            declare
               First : Natural := I + Pattern'Length;
               Last  : Natural;
            begin
               while First <= Line'Last and then Line (First) = ' ' loop
                  First := First + 1;
               end loop;
               if Line (First) = '"' then
                  First := First + 1;
                  Last := First;
                  while Line (Last) /= '"' loop
                     Last := Last + 1;
                  end loop;
                  return Parse (Line (First .. Last - 1));
               end if;
               Last := First;
               while Last <= Line'Last
                 and then Line (Last) not in ',' | '}' | ' '
               loop
                  Last := Last + 1;
               end loop;
               return Parse (Line (First .. Last - 1));
            end;
         end if;
      end loop;
      raise Fixture_Error with "key " & Key & " missing";
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number for key " & Key;
   end Number;

   function Tolerance (Head, Function_Name : String) return Long_Float is
      Pattern : constant String := """" & Function_Name & """:";
      Marker  : constant String := """tolerance_rel_by_function"":";
      Start   : Natural := 0;
   begin
      for I in Head'First .. Head'Last - Marker'Length + 1 loop
         if Head (I .. I + Marker'Length - 1) = Marker then
            Start := I + Marker'Length;
            exit;
         end if;
      end loop;
      if Start > 0 then
         declare
            Stop : Natural := Start;
         begin
            while Head (Stop) /= '}' loop
               Stop := Stop + 1;
            end loop;
            declare
               Inner : constant String := "{" & Head (Start .. Stop);
            begin
               if Function_Name'Length > 0
                 and then (for some I in
                             Inner'First .. Inner'Last - Pattern'Length + 1 =>
                             Inner (I .. I + Pattern'Length - 1) = Pattern)
               then
                  return Number (Inner, Function_Name);
               end if;
            end;
         end;
      end if;
      return Number (Head, "tolerance_rel");
   end Tolerance;

   function Within (Actual, Expected, Tolerance : Long_Float) return Boolean is
      Scale       : Long_Float := abs Expected;
      Delta_Value : Long_Float;
   begin
      if Expected /= Expected or else abs Expected = Inf then
         return
           (Actual /= Actual and then Expected /= Expected)
           or else Actual = Expected;
      end if;
      if Scale = 0.0 then
         Scale := 1.0;
      end if;
      Delta_Value := abs (Actual - Expected) / Scale;
      return Delta_Value = Delta_Value and then Delta_Value <= Tolerance;
   end Within;
end Fixture_Reader;
