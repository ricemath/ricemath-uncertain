with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Uncertain;
with Ricemath_Uncertain.Numbers;

package body Doc_Example is
   package N is new Ricemath_Uncertain.Numbers (Long_Float);
   use N;

   function Image (Value : Long_Float) return String;
   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 2, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Image;

   function Line (Name : String; Value : Uncertain) return String;
   function Line (Name : String; Value : Uncertain) return String is
   begin
      return
        Name
        & ": "
        & Image (Nominal (Value))
        & " +/- "
        & Image (Std_Dev (Value))
        & Ada.Characters.Latin_1.LF;
   end Line;

   function Run return String is
      X   : constant Uncertain := New_Input (3.0, 0.4).Value;
      Y   : constant Uncertain := New_Input (2.0, 0.3).Value;
      Bad : constant Input_Result := New_Input (1.0, -0.1);
   begin
      return
        Line ("sum", X + Y)
        & Line ("product", X * Y)
        & "invalid deviation: "
        & Ricemath_Uncertain.Error_Text (Bad.Failure)
        & Ada.Characters.Latin_1.LF;
   end Run;
end Doc_Example;
