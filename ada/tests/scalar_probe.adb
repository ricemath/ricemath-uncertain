with Ada.Text_IO;
with Ricemath_Uncertain.Long_Float_Types;

--  Floating-point replay uses native math and cannot be proved in SPARK.

procedure Scalar_Probe with SPARK_Mode => Off is
   package H renames Ricemath_Uncertain.Long_Float_Types.Scalar;
   package IO is new Ada.Text_IO.Float_IO (Long_Float);
   function Evaluate (Op : String; X, Y : Long_Float) return Long_Float;
   function Evaluate (Op : String; X, Y : Long_Float) return Long_Float is
   begin
      if Op = "exp" then
         return H.Exp (X);
      elsif Op = "exp2" then
         return H.Exp2 (X);
      elsif Op = "exp_m1" then
         return H.Exp_M1 (X);
      elsif Op = "ln" then
         return H.Ln (X);
      elsif Op = "ln_1p" then
         return H.Ln_1p (X);
      elsif Op = "log10" then
         return H.Log10 (X);
      elsif Op = "log2" then
         return H.Log2 (X);
      elsif Op = "log" then
         return H.Ln (X) / H.Ln (Y);
      elsif Op = "sqrt" then
         return H.Sqrt (X);
      elsif Op = "cbrt" then
         return H.Cbrt (X);
      elsif Op = "pow" or else Op = "powf" or else Op = "powi" then
         return H.Pow (X, Y);
      elsif Op = "sin" then
         return H.Sin (X);
      elsif Op = "cos" then
         return H.Cos (X);
      elsif Op = "tan" then
         return H.Tan (X);
      elsif Op = "asin" then
         return H.Asin (X);
      elsif Op = "acos" then
         return H.Acos (X);
      elsif Op = "atan" then
         return H.Atan (X);
      elsif Op = "atan2" then
         return H.Atan2 (Y => X, X => Y);
      elsif Op = "sinh" then
         return H.Sinh (X);
      elsif Op = "cosh" then
         return H.Cosh (X);
      elsif Op = "tanh" then
         return H.Tanh (X);
      elsif Op = "asinh" then
         return H.Asinh (X);
      elsif Op = "acosh" then
         return H.Acosh (X);
      elsif Op = "atanh" then
         return H.Atanh (X);
      elsif Op = "hypot" then
         return H.Hypot (X, Y);
      elsif Op = "abs" then
         return H.Fabs (X);
      elsif Op = "erf" then
         return H.Erf (X);
      elsif Op = "erfc" then
         return H.Erfc (X);
      elsif Op = "gamma" then
         return H.Tgamma (X);
      elsif Op = "lgamma" then
         return H.Lgamma (X);
      elsif Op = "floor" then
         return H.Floor (X);
      elsif Op = "round" then
         return H.Round (X);
      elsif Op = "copysign" then
         return H.Copy_Sign (X, Y);
      elsif Op = "fmax" then
         return H.Fmax (X, Y);
      end if;
      raise Program_Error with "unknown scalar operation " & Op;
   end Evaluate;
begin
   while not Ada.Text_IO.End_Of_File loop
      declare
         Op : constant String := Ada.Text_IO.Get_Line;
         X  : constant Long_Float := Long_Float'Value (Ada.Text_IO.Get_Line);
         Y  : constant Long_Float := Long_Float'Value (Ada.Text_IO.Get_Line);
      begin
         declare
            Value : constant Long_Float := Evaluate (Op, X, Y);
         begin
            if H.Is_NaN (Value) then
               Ada.Text_IO.Put ("nan");
            elsif Value = H.Infinity then
               Ada.Text_IO.Put ("inf");
            elsif Value = -H.Infinity then
               Ada.Text_IO.Put ("-inf");
            else
               IO.Put (Value, Fore => 1, Aft => 17, Exp => 3);
            end if;
         end;
         Ada.Text_IO.New_Line;
      end;
   end loop;
end Scalar_Probe;
