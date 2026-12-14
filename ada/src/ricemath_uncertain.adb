package body Ricemath_Uncertain
  with SPARK_Mode => On
is
   function Image (Value : Natural) return String
   with Post => Image'Result'Length <= Natural'Width;
   function Image (Value : Natural) return String is
      Text : constant String := Natural'Image (Value);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   function Error_Text (Item : Error) return String is
   begin
      case Item.Kind is
         when Invalid_Std_Dev           =>
            return "standard deviation must be nonnegative and not NaN";

         when Dimension_Mismatch        =>
            return "covariance dimensions do not match nominal values";

         when Non_Finite_Covariance     =>
            return "covariance entries must be finite";

         when Not_Symmetric             =>
            return "covariance matrix is not symmetric";

         when Not_Positive_Semidefinite =>
            return "covariance matrix is not positive semidefinite";

         when Var_Id_Exhausted          =>
            return "independent input identities exhausted";

         when Length_Mismatch           =>
            return
              "batch length mismatch: a "
              & Image (Item.A)
              & ", b "
              & Image (Item.B)
              & ", out "
              & Image (Item.Output_Length);

         when Step_Required             =>
            return "input " & Image (Item.Index) & " is zero and needs a step";

         when Invalid_Step              =>
            return "invalid step for input " & Image (Item.Index);

         when Non_Finite_Result         =>
            if not Item.Has_Index then
               return "non-finite value at the centre";
            end if;
            return
              "non-finite value at input "
              & Image (Item.Input_Index)
              & (if Item.Upper then ", plus step" else ", minus step");

         when Function_Error            =>
            return "function error: " & Item.Message;
      end case;
   end Error_Text;
end Ricemath_Uncertain;
