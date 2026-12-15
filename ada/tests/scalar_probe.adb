with Ada.Text_IO;
with Ricemath_Uncertain.Long_Float_Types;

--  Floating-point replay uses native math and cannot be proved in SPARK.

procedure Scalar_Probe with SPARK_Mode => Off is
   package H renames Ricemath_Uncertain.Long_Float_Types.Scalar;
   package IO is new Ada.Text_IO.Float_IO (Long_Float);
   type Unary_Operation is
     (Exp,
      Exp2,
      Exp_M1,
      Ln,
      Ln_1p,
      Log10,
      Log2,
      Sqrt,
      Cbrt,
      Sin,
      Cos,
      Tan,
      Asin,
      Acos,
      Atan,
      Sinh,
      Cosh,
      Tanh,
      Asinh,
      Acosh,
      Atanh,
      Fabs,
      Erf,
      Erfc,
      Tgamma,
      Lgamma,
      Floor,
      Round);
   type Unary_Function is access function (X : Long_Float) return Long_Float;
   Functions : constant array (Unary_Operation) of Unary_Function :=
     [H.Exp'Access,
      H.Exp2'Access,
      H.Exp_M1'Access,
      H.Ln'Access,
      H.Ln_1p'Access,
      H.Log10'Access,
      H.Log2'Access,
      H.Sqrt'Access,
      H.Cbrt'Access,
      H.Sin'Access,
      H.Cos'Access,
      H.Tan'Access,
      H.Asin'Access,
      H.Acos'Access,
      H.Atan'Access,
      H.Sinh'Access,
      H.Cosh'Access,
      H.Tanh'Access,
      H.Asinh'Access,
      H.Acosh'Access,
      H.Atanh'Access,
      H.Fabs'Access,
      H.Erf'Access,
      H.Erfc'Access,
      H.Tgamma'Access,
      H.Lgamma'Access,
      H.Floor'Access,
      H.Round'Access];
   function Evaluate (Op : String; X, Y : Long_Float) return Long_Float;
   function Evaluate (Op : String; X, Y : Long_Float) return Long_Float is
   begin
      if Op = "log" then
         return H.Ln (X) / H.Ln (Y);
      elsif Op = "pow" or else Op = "powf" or else Op = "powi" then
         return H.Pow (X, Y);
      elsif Op = "atan2" then
         return H.Atan2 (Y => X, X => Y);
      elsif Op = "hypot" then
         return H.Hypot (X, Y);
      elsif Op = "copysign" then
         return H.Copy_Sign (X, Y);
      elsif Op = "fmax" then
         return H.Fmax (X, Y);
      end if;
      return
        Functions
          (Unary_Operation'Value
             ((if Op = "abs"
               then "fabs"
               elsif Op = "gamma"
               then "tgamma"
               else Op))).all (X);
   end Evaluate;
   function Read_Real return Long_Float;
   function Read_Real return Long_Float is
      Text : constant String := Ada.Text_IO.Get_Line;
   begin
      return
        (if Text = "NaN"
         then H.NaN
         elsif Text = "Inf"
         then H.Infinity
         elsif Text = "-Inf"
         then -H.Infinity
         else Long_Float'Value (Text));
   end Read_Real;
begin
   while not Ada.Text_IO.End_Of_File loop
      declare
         Op : constant String := Ada.Text_IO.Get_Line;
         X  : constant Long_Float := Read_Real;
         Y  : constant Long_Float := Read_Real;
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
