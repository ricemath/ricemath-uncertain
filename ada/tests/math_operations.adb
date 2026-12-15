with Ada.Text_IO;
with Interfaces;
--  Native floating-point test operations cannot be proved in SPARK.

package body Math_Operations
  with SPARK_Mode => Off
is
   package IO is new Ada.Text_IO.Float_IO (Real);
   function Read_Real return Real;
   function Read_Real return Real is
      Text : constant String := Ada.Text_IO.Get_Line;
   begin
      return
        (if Text = "NaN"
         then H.NaN
         elsif Text = "Inf"
         then H.Infinity
         elsif Text = "-Inf"
         then -H.Infinity
         else Real'Value (Text));
   end Read_Real;
   procedure Put (X : Real);
   procedure Put (X : Real) is
   begin
      if H.Is_NaN (X) then
         Ada.Text_IO.Put ("nan");
      elsif X = H.Infinity then
         Ada.Text_IO.Put ("inf");
      elsif X = -H.Infinity then
         Ada.Text_IO.Put ("-inf");
      elsif X = 0.0 and then H.Copy_Sign (1.0, X) < 0.0 then
         Ada.Text_IO.Put ("-0.0");
      else
         IO.Put (X, Fore => 1, Aft => 17, Exp => 3);
      end if;
      Ada.Text_IO.Put (" ");
   end Put;
   function Evaluate (Op : String; X, Y : Real) return M.Evaluation;
   function Evaluate (Op : String; X, Y : Real) return M.Evaluation is
   begin
      if Op = "log" then
         return M.D_Log (X, Y);
      elsif Op = "powf" then
         return M.D_Powf (X, Y);
      elsif Op = "powi" then
         return M.D_Powi (X, Interfaces.Integer_32 (Y));
      elsif Op = "pow" then
         return M.D_Pow (X, Y);
      elsif Op = "atan2" then
         return M.D_Atan2 (Y => X, X => Y);
      elsif Op = "hypot" then
         return M.D_Hypot (X, Y);
      elsif Op = "digamma" then
         return (M.Digamma (X), 0.0, 0.0);
      elsif Op = "box_muller" then
         declare
            V : constant M.Real_Pair := M.Box_Muller (X, Y);
         begin
            return (V.First, V.Second, 0.0);
         end;
      end if;
      if Op = "exp" then
         return M.D_Exp (X);
      end if;
      if Op = "exp2" then
         return M.D_Exp2 (X);
      end if;
      if Op = "exp_m1" then
         return M.D_Exp_M1 (X);
      end if;
      if Op = "ln" then
         return M.D_Ln (X);
      end if;
      if Op = "ln_1p" then
         return M.D_Ln_1p (X);
      end if;
      if Op = "log10" then
         return M.D_Log10 (X);
      end if;
      if Op = "log2" then
         return M.D_Log2 (X);
      end if;
      if Op = "sin" then
         return M.D_Sin (X);
      end if;
      if Op = "cos" then
         return M.D_Cos (X);
      end if;
      if Op = "tan" then
         return M.D_Tan (X);
      end if;
      if Op = "asin" then
         return M.D_Asin (X);
      end if;
      if Op = "acos" then
         return M.D_Acos (X);
      end if;
      if Op = "sinh" then
         return M.D_Sinh (X);
      end if;
      if Op = "cosh" then
         return M.D_Cosh (X);
      end if;
      if Op = "asinh" then
         return M.D_Asinh (X);
      end if;
      if Op = "acosh" then
         return M.D_Acosh (X);
      end if;
      if Op = "atanh" then
         return M.D_Atanh (X);
      end if;
      if Op = "abs" then
         return M.D_Abs (X);
      end if;
      if Op = "erf" then
         return M.D_Erf (X);
      end if;
      if Op = "erfc" then
         return M.D_Erfc (X);
      end if;
      if Op = "sqrt" then
         return M.D_Sqrt (X);
      end if;
      if Op = "cbrt" then
         return M.D_Cbrt (X);
      end if;
      if Op = "atan" then
         return M.D_Atan (X);
      end if;
      if Op = "tanh" then
         return M.D_Tanh (X);
      end if;
      if Op = "gamma" then
         return M.D_Gamma (X);
      end if;
      raise Constraint_Error with "unknown math operation: " & Op;
   end Evaluate;
   --  Fixtures compose the scalar result with x+32.
   --  Keep Rust arithmetic order.
   procedure Compose (V : in out M.Evaluation; Wrap : String; X : Real);
   procedure Compose (V : in out M.Evaluation; Wrap : String; X : Real) is
      B : constant Real := X + 32.0;
   begin
      if Wrap = "add" then
         V.Nominal := V.Nominal + B;
         V.Left := V.Left + 1.0;
      elsif Wrap = "sub" then
         V.Nominal := V.Nominal - B;
         V.Left := V.Left - 1.0;
      elsif Wrap = "mul" then
         V.Left := V.Left * B + V.Nominal;
         V.Right := V.Right * B;
         V.Nominal := V.Nominal * B;
      elsif Wrap = "div" then
         V.Left := V.Left / B + V.Nominal * (-(1.0 / B) / B);
         V.Right := V.Right / B;
         V.Nominal := V.Nominal / B;
      end if;
   end Compose;
   procedure Run is
      Op   : constant String := Ada.Text_IO.Get_Line;
      X    : constant Real := Read_Real;
      Y    : constant Real := Read_Real;
      Wrap : constant String := Ada.Text_IO.Get_Line;
      Off  : constant Real := Read_Real;
      V    : M.Evaluation := Evaluate (Op, X, Y);
   begin
      Compose (V, Wrap, X);
      Put (V.Nominal);
      Put (V.Left);
      Put (V.Right);
      Put (H.Hypot (V.Left * 0.25 + V.Right * Off, V.Right * 0.25));
      Ada.Text_IO.New_Line;
   end Run;
end Math_Operations;
