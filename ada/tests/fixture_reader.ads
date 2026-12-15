--  Reader and replay helper for the fixture files of tests/fixtures/.
package Fixture_Reader is
   Fixture_Error : exception;
   --  The message of Fixture_Error names the line.

   --  JSONL: rows after the header line. JSON: elements of "cases".
   function Count_Rows (Path : String) return Natural;

   --  Header line of a JSONL file.
   function Header (Path : String) return String;

   --  Row N (1 is the first row after the header) of a JSONL file.
   function Row (Path : String; N : Positive) return String;

   --  A top-level number or numeric string of a row; nan and inf are read.
   function Number (Line, Key : String) return Long_Float;

   --  Tolerance of a fixture row: the override of the function,
   --  else the default.
   function Tolerance (Head, Function_Name : String) return Long_Float;

   --  The replay rule: non-finite values must match, others by relative error.
   function Within
     (Actual, Expected, Tolerance : Long_Float) return Boolean;
end Fixture_Reader;
