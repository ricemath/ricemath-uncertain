with Ada.Text_IO;
with Interfaces;
with Ricemath_Uncertain.Math;
with Ricemath_Uncertain.Float_Helpers;
--  Native floating-point replay cannot be proved in SPARK.
procedure Math_Probe with SPARK_Mode => Off is
   generic
      type Real is digits <>;
   procedure Process;
   procedure Process is
      package M is new Ricemath_Uncertain.Math (Real);
      package H is new Ricemath_Uncertain.Float_Helpers (Real);
      package IO is new Ada.Text_IO.Float_IO (Real);
      type Operation is
        (Exp, Exp2, Exp_M1, Ln, Ln_1p, Log10, Log2, Sqrt, Cbrt,
         Sin, Cos, Tan, Asin, Acos, Atan, Sinh, Cosh, Tanh, Asinh,
         Acosh, Atanh, Abs_Op, Erf, Erfc, Gamma);
      type Unary is access function (X : Real) return M.Evaluation;
      Functions : constant array (Operation) of Unary :=
        [M.D_Exp'Access, M.D_Exp2'Access, M.D_Exp_M1'Access,
         M.D_Ln'Access, M.D_Ln_1p'Access, M.D_Log10'Access,
         M.D_Log2'Access, M.D_Sqrt'Access, M.D_Cbrt'Access,
         M.D_Sin'Access, M.D_Cos'Access, M.D_Tan'Access,
         M.D_Asin'Access, M.D_Acos'Access, M.D_Atan'Access,
         M.D_Sinh'Access, M.D_Cosh'Access, M.D_Tanh'Access,
         M.D_Asinh'Access, M.D_Acosh'Access, M.D_Atanh'Access,
         M.D_Abs'Access, M.D_Erf'Access, M.D_Erfc'Access, M.D_Gamma'Access];
      function Read_Real return Real;
      function Read_Real return Real is
         Text : constant String := Ada.Text_IO.Get_Line;
      begin
         return (if Text = "NaN" then H.NaN
                 elsif Text = "Inf" then H.Infinity
                 elsif Text = "-Inf" then -H.Infinity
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
            return M.D_Atan2 (X, Y);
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
         return Functions (Operation'Value
           ((if Op = "abs" then "abs_op" else Op))).all (X);
      end Evaluate;
      --  Fixtures compose the scalar result with x+32. Keep Rust arithmetic order.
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
      procedure Run;
      procedure Run is
         Op : constant String := Ada.Text_IO.Get_Line;
         X : constant Real := Read_Real;
         Y : constant Real := Read_Real;
         Wrap : constant String := Ada.Text_IO.Get_Line;
         Off : constant Real := Read_Real;
         V : M.Evaluation := Evaluate (Op, X, Y);
      begin
         Compose (V, Wrap, X);
         Put (V.Nominal);
         Put (V.Left);
         Put (V.Right);
         Put (H.Hypot (V.Left * 0.25 + V.Right * Off, V.Right * 0.25));
         Ada.Text_IO.New_Line;
      end Run;
   begin
      Run;
   end Process;
   procedure Wide is new Process (Long_Float);
   procedure Narrow is new Process (Float);
begin
   while not Ada.Text_IO.End_Of_File loop
      declare
         Precision : constant String := Ada.Text_IO.Get_Line;
      begin
         if Precision = "32" then
            Narrow;
         else
            Wide;
         end if;
      end;
   end loop;
end Math_Probe;
