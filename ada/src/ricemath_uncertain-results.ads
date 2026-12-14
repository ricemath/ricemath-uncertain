generic
   type Value_Type is private;
package Ricemath_Uncertain.Results with SPARK_Mode => On is
   --  Failure is a value. Reading the other variant is a caller error.
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Value_Type;

         when False =>
            Failure : Error;
      end case;
   end record;
end Ricemath_Uncertain.Results;
