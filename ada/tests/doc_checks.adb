with Ada.Containers.Indefinite_Vectors;
with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Doc_Example;
--  Text handling only; nothing here is provable in SPARK.

package body Doc_Checks
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   package Lines is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   Page : constant String := "docs/ada.md";

   function Read (Path : String) return Lines.Vector;
   function Read (Path : String) return Lines.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Lines.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   --  The lines of the fenced block that follows Marker.
   function Block (Text : Lines.Vector; Marker : String) return Lines.Vector;
   function Block (Text : Lines.Vector; Marker : String) return Lines.Vector is
      Result : Lines.Vector;
      Inside : Boolean := False;
      Found  : Boolean := False;
   begin
      for Line of Text loop
         if Inside then
            exit when Line = "```";
            Result.Append (Line);
         elsif Found and then Line'Length > 3 and then Line (1 .. 3) = "```"
         then
            Inside := True;
         elsif Line = Marker then
            Found := True;
         end if;
      end loop;
      Assert (Inside, "page has no block after " & Marker);
      return Result;
   end Block;

   procedure Same (Actual, Expected : Lines.Vector; What : String);
   procedure Same (Actual, Expected : Lines.Vector; What : String) is
   begin
      for I in 1 .. Natural'Min (Actual.Last_Index, Expected.Last_Index) loop
         Assert
           (Actual (I) = Expected (I),
            What
            & ", line"
            & Integer'Image (I)
            & ": page has '"
            & Expected (I)
            & "' but code has '"
            & Actual (I)
            & "'");
      end loop;
      Assert
        (Actual.Last_Index = Expected.Last_Index,
         What & ": the line counts differ");
   end Same;

   --  Given the page, when the code and output blocks are read, then they
   --  equal ada/examples/doc_example.adb and the output of Doc_Example.Run.
   procedure Example_Matches_Page (T : in out Test) is
      pragma Unreferenced (T);
      Text   : constant Lines.Vector := Read (Page);
      Output : Lines.Vector;
      Start  : Positive := 1;
      Run    : constant String := Doc_Example.Run;
   begin
      Same
        (Read ("ada/examples/doc_example.adb"),
         Block (Text, "<!-- ada-example-code -->"),
         "example code");
      for I in Run'Range loop
         if Run (I) = Ada.Characters.Latin_1.LF then
            Output.Append (Run (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Same (Output, Block (Text, "<!-- ada-example-output -->"), "output");
   end Example_Matches_Page;

   function Has_Section (Text : Lines.Vector; Name : String) return Boolean;
   function Has_Section (Text : Lines.Vector; Name : String) return Boolean is
      Head : constant String := "### " & Name;
   begin
      for Line of Text loop
         if Line = Head
           or else
             (Line'Length > Head'Length
              and then Line (1 .. Head'Length + 1) = Head & " ")
         then
            return True;
         end if;
      end loop;
      return False;
   end Has_Section;

   --  Given the specs, when each public function is read, then the page has
   --  a section with that name. Internal helpers are listed in Skip.
   procedure Every_Function_Has_Section (T : in out Test) is
      pragma Unreferenced (T);
      Text  : constant Lines.Vector := Read (Page);
      Specs : constant array (1 .. 2) of access constant String :=
        [new String'("ada/src/ricemath_uncertain-numbers.ads"),
         new String'("ada/src/ricemath_uncertain-numbers-mc.ads")];
      Head  : constant String := "   function ";
      Count : Natural := 0;
   begin
      for Spec of Specs loop
         for Line of Read (Spec.all) loop
            if Line'Length > Head'Length
              and then Line (1 .. Head'Length) = Head
              and then Line (Head'Length + 1) /= '"'
            then
               declare
                  Rest : constant String := Line (Head'Length + 1 .. Line'Last);
                  Stop : constant Natural := Ada.Strings.Fixed.Index (Rest, " ");
                  Name : constant String :=
                    Rest (1 .. (if Stop = 0 then Rest'Last else Stop - 1));
               begin
                  if Name not in "Apply" | "Cholesky" then
                     Count := Count + 1;
                     Assert (Has_Section (Text, Name), Name & " has no section");
                  end if;
               end;
            end if;
         end loop;
      end loop;
      Assert (Count > 40, "too few functions found");
   end Every_Function_Has_Section;
end Doc_Checks;
