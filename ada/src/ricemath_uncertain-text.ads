--  Native floating-point text conversion uses the Ada runtime.
package Ricemath_Uncertain.Text
  with SPARK_Mode => Off
is
   type Parsed_Value is record
      Value       : Long_Float;
      Uncertainty : Long_Float;
   end record;

   --  Finite decimal output, with no common exponent and 1 to 3 spread digits.
   function Format
     (Value, Uncertainty : Long_Float;
      Digits_Count       : Positive := 2) return String;

   --  Read decimal numbers, +/- pairs and last-place parenthesis notation.
   --  Bad syntax or a negative uncertainty raises Constraint_Error.
   function Parse
     (Text               : String;
      Implied_Last_Digit : Boolean := False) return Parsed_Value;
end Ricemath_Uncertain.Text;
