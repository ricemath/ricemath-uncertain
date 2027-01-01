with Ada.Strings.Fixed;

--  Native floating-point text conversion uses the Ada runtime.

package body Ricemath_Uncertain.Text
  with SPARK_Mode => Off
is
   use Ada.Strings.Fixed;

   function Decimal (Value : Long_Float) return String;
   function Decimal (Value : Long_Float) return String is
      --  Extract binary digits exactly, then use decimal integer arithmetic.
      Buffer   : String (1 .. 1600) := [others => '0'];
      Fraction : Long_Float := Long_Float'Fraction (abs Value);
      Power    : constant Integer :=
        Long_Float'Exponent (abs Value) - Long_Float'Machine_Mantissa;
      procedure Multiply (Factor : Positive; Extra : Natural := 0);
      procedure Multiply (Factor : Positive; Extra : Natural := 0) is
         Carry : Natural := Extra;
         Digit : Natural;
      begin
         for I in reverse Buffer'Range loop
            Digit :=
              (Character'Pos (Buffer (I)) - Character'Pos ('0'))
              * Factor
              + Carry;
            Buffer (I) := Character'Val (Character'Pos ('0') + Digit mod 10);
            Carry := Digit / 10;
         end loop;
      end Multiply;
   begin
      for I in 1 .. Long_Float'Machine_Mantissa loop
         Fraction := Fraction * 2.0;
         Multiply (2, (if Fraction >= 1.0 then 1 else 0));
         if Fraction >= 1.0 then
            Fraction := Fraction - 1.0;
         end if;
      end loop;
      for I in 1 .. abs Power loop
         Multiply ((if Power < 0 then 5 else 2));
      end loop;
      declare
         Point : constant Integer := Buffer'Last + Integer'Min (Power, 0);
         First : Positive := Buffer'First;
      begin
         while First < Point and then Buffer (First) = '0' loop
            First := First + 1;
         end loop;
         return
           (1 .. 320 - (Point - First + 1) => '0')
           & Buffer (First .. Point)
           & "."
           & Buffer (Point + 1 .. Buffer'Last)
           & (1 .. 1100 - (Buffer'Last - Point) => '0');
      end;
   end Decimal;

   function Place_Of (Text : String) return Integer;
   function Place_Of (Text : String) return Integer is
      Dot : constant Positive := Index (Text, ".");
   begin
      for I in Text'Range loop
         if Text (I) in '1' .. '9' then
            return Dot - I - (if I < Dot then 1 else 0);
         end if;
      end loop;
      return 0;
   end Place_Of;

   function Rounded (Value : Long_Float; Place : Integer) return String;
   function Rounded (Value : Long_Float; Place : Integer) return String is
      Raw   : constant String := Decimal (Value);
      Dot   : constant Positive := Index (Raw, ".");
      Text  : String :=
        "0" & Raw (Raw'First .. Dot - 1) & Raw (Dot + 1 .. Raw'Last);
      Keep  : constant Integer := Dot - Place;
      Carry : Boolean := False;
      First : Positive := Text'First;
   begin
      if Keep < Text'First or Keep >= Text'Last then
         raise Constraint_Error with "decimal place outside range";
      end if;
      Carry := Text (Keep + 1) > '5';
      if Text (Keep + 1) = '5' then
         Carry :=
           (Character'Pos (Text (Keep)) - Character'Pos ('0')) mod 2 = 1;
         for I in Keep + 2 .. Text'Last loop
            Carry := Carry or Text (I) /= '0';
         end loop;
      end if;
      Text (Keep + 1 .. Text'Last) := [others => '0'];
      for I in reverse Text'First .. Keep loop
         exit when not Carry;
         if Text (I) = '9' then
            Text (I) := '0';
         else
            Text (I) := Character'Succ (Text (I));
            Carry := False;
         end if;
      end loop;
      while First < Dot and then Text (First) = '0' loop
         First := First + 1;
      end loop;
      return
        (if Value < 0.0 or else Index (Long_Float'Image (Value), "-") = 1
         then "-"
         else "")
        & Text (First .. Dot)
        & (if Place < 0 then "." & Text (Dot + 1 .. Keep) else "");
   end Rounded;

   function Format
     (Value, Uncertainty : Long_Float; Digits_Count : Positive := 2)
      return String
   is
      Place : Integer;
   begin
      if Digits_Count > 3
        or else Uncertainty < 0.0
        or else not (abs Value <= Long_Float'Last)
        or else not (Uncertainty <= Long_Float'Last)
      then
         raise Constraint_Error with "invalid format input";
      end if;
      if Uncertainty = 0.0 then
         return Trim (Long_Float'Image (Value), Ada.Strings.Both) & "+/-0";
      end if;
      Place := Place_Of (Decimal (Uncertainty)) - Digits_Count + 1;
      declare
         U : constant Long_Float :=
           Long_Float'Value (Rounded (Uncertainty, Place));
      begin
         Place := Place_Of (Decimal (U)) - Digits_Count + 1;
      end;
      return Rounded (Value, Place) & "+/-" & Rounded (Uncertainty, Place);
   end Format;

   function Number (Text : String) return Long_Float;
   function Number (Text : String) return Long_Float is
      T : constant String := Trim (Text, Ada.Strings.Both);
   begin
      if T'Length = 0 then
         raise Constraint_Error with "empty number";
      end if;
      for C of T loop
         if C not in '0' .. '9' | '.' | '+' | '-' | 'e' | 'E' then
            raise Constraint_Error with "invalid decimal number";
         end if;
      end loop;
      return Long_Float'Value (T);
   end Number;

   function Last_Place (Text : String) return Integer;
   function Last_Place (Text : String) return Integer is
      E    : Natural := Index (Text, "e");
      D    : constant Natural := Index (Text, ".");
      P    : Integer := 0;
      Stop : Natural := Text'Last;
   begin
      if E = 0 then
         E := Index (Text, "E");
      end if;
      if E /= 0 then
         P := Integer'Value (Text (E + 1 .. Text'Last));
         Stop := E - 1;
      end if;
      return P - (if D = 0 then 0 else Stop - D);
   end Last_Place;

   function Parse
     (Text : String; Implied_Last_Digit : Boolean := False) return Parsed_Value
   is
      T      : constant String := Trim (Text, Ada.Strings.Both);
      PM     : constant Natural := Index (T, "+/-");
      Open   : constant Natural := Index (T, "(");
      Close  : constant Natural := Index (T, ")");
      Result : Parsed_Value := (0.0, 0.0);
   begin
      if PM /= 0 then
         Result :=
           (Number (T (T'First .. PM - 1)), Number (T (PM + 3 .. T'Last)));
      elsif Open /= 0 then
         if Close <= Open then
            raise Constraint_Error with "missing closing parenthesis";
         end if;
         Result.Value := Number (T (T'First .. Open - 1));
         Result.Uncertainty := Number (T (Open + 1 .. Close - 1));
         if Index (T (Open + 1 .. Close - 1), ".") = 0 then
            Result.Uncertainty :=
              Result.Uncertainty * 10.0**Last_Place (T (T'First .. Open - 1));
         end if;
         if Close < T'Last then
            if T (Close + 1) not in 'e' | 'E' then
               raise Constraint_Error with "trailing text";
            end if;
            declare
               Scale : constant Long_Float :=
                 10.0**Integer'Value (T (Close + 2 .. T'Last));
            begin
               Result.Value := Result.Value * Scale;
               Result.Uncertainty := Result.Uncertainty * Scale;
            end;
         end if;
      else
         Result.Value := Number (T);
         if Implied_Last_Digit then
            Result.Uncertainty := 10.0**Last_Place (T);
         end if;
      end if;
      if Result.Uncertainty < 0.0
        or else not (Result.Uncertainty <= Long_Float'Last)
        or else not (abs Result.Value <= Long_Float'Last)
      then
         raise Constraint_Error with "invalid parsed value";
      end if;
      return Result;
   end Parse;
end Ricemath_Uncertain.Text;
