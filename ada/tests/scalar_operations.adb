with Ricemath_Uncertain.Long_Float_Types;

package body Scalar_Operations
  with SPARK_Mode => Off
is
   package H renames Ricemath_Uncertain.Long_Float_Types.Scalar;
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
end Scalar_Operations;
