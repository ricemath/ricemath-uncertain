package Ricemath_Uncertain
  with SPARK_Mode => On
is
   Version     : constant String := "0.1.1";
   Batch_Chunk : constant Positive := 64;

   type Error_Kind is
     (Invalid_Std_Dev,
      Dimension_Mismatch,
      Non_Finite_Covariance,
      Not_Symmetric,
      Not_Positive_Semidefinite,
      Var_Id_Exhausted,
      Length_Mismatch,
      Step_Required,
      Invalid_Step,
      Non_Finite_Result,
      Function_Error);

   --  Indices and lengths use Rust's zero-based convention.
   type Error
     (Kind           : Error_Kind;
      Message_Length : Natural)
   is record
      case Kind is
         when Length_Mismatch =>
            A, B, Output_Length : Natural := 0;

         when Step_Required | Invalid_Step =>
            Index : Natural := 0;

         when Non_Finite_Result =>
            Has_Index   : Boolean := False;
            Input_Index : Natural := 0;
            Upper       : Boolean := False;

         when Function_Error =>
            Message : String (1 .. Message_Length);

         when others =>
            null;
      end case;
   end record;

   --  Leave room for the function-error prefix in an Ada String.
   function Error_Text (Item : Error) return String
   with
     Pre =>
       (if Item.Kind = Function_Error
        then Item.Message_Length <= Natural'Last - 16);

   type Var_Id is private;
private
   type Var_Id is mod 2**64;
end Ricemath_Uncertain;
