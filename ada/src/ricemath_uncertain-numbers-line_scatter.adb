--  Native floating-point arithmetic cannot be proved in SPARK.

package body Ricemath_Uncertain.Numbers.Line_Scatter
  with SPARK_Mode => Off
is
   use Interfaces;
   use type F.Fit_Error;
   Max_Iter : constant := 1000;
   Tol      : constant Real := 1.0e-14;
   --  Same as the Rust code: 2 * pi, and the machine epsilon of binary64.
   Two_Pi   : constant Real := 2.0 * 3.141_592_653_589_793_238_462_643_383_279;
   Eps_64   : constant Real := 2.220_446_049_250_313e-16;

   function Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Fail (E : Fit_Error) return Line_Result
   is (Success => False, Error => E);

   function Zero (A : Real_Array) return Real_Array;
   function Zero (A : Real_Array) return Real_Array is
      R : Real_Array (0 .. A'Length - 1);
   begin
      for I in R'Range loop
         R (I) := A (A'First + I);
      end loop;
      return R;
   end Zero;

   function All_Finite (V : Real_Array) return Boolean;
   function All_Finite (V : Real_Array) return Boolean is
   begin
      for E of V loop
         if not Finite (E) then
            return False;
         end if;
      end loop;
      return True;
   end All_Finite;

   --  True when every uncertainty (and correlation) is acceptable.
   function Uncertainties_Valid
     (Sx, Sy, Rho : Real_Array; Sy_May_Be_Zero : Boolean) return Boolean;
   function Uncertainties_Valid
     (Sx, Sy, Rho : Real_Array; Sy_May_Be_Zero : Boolean) return Boolean is
   begin
      for E of Sx loop
         if E < 0.0 then
            return False;
         end if;
      end loop;
      for E of Sy loop
         if E < 0.0 or else (not Sy_May_Be_Zero and then E = 0.0) then
            return False;
         end if;
      end loop;
      for E of Rho loop
         if not (Finite (E) and then E > -1.0 and then E < 1.0) then
            return False;
         end if;
      end loop;
      return True;
   end Uncertainties_Valid;

   --  Checks of the Rust ls_check: lengths first, then the number of
   --  points, then finite values, then the uncertainties.
   procedure Check
     (X, Y, Sx, Sy, Rho : Real_Array;
      Min_Points        : Natural;
      Sy_May_Be_Zero    : Boolean;
      Err               : out Fit_Error;
      Ok                : out Boolean);
   procedure Check
     (X, Y, Sx, Sy, Rho : Real_Array;
      Min_Points        : Natural;
      Sy_May_Be_Zero    : Boolean;
      Err               : out Fit_Error;
      Ok                : out Boolean)
   is
      N : constant Natural := X'Length;
   begin
      Ok := False;
      Err := F.Singular;
      if Y'Length /= N
        or else Sx'Length /= N
        or else Sy'Length /= N
        or else (Rho'Length /= 0 and then Rho'Length /= N)
      then
         Err := F.Dimension_Mismatch;
      elsif N < Min_Points then
         Err := F.Too_Few_Points;
      elsif not (All_Finite (X)
                 and then All_Finite (Y)
                 and then All_Finite (Sx)
                 and then All_Finite (Sy))
      then
         Err := F.Non_Finite;
      else
         Err := F.Invalid_Uncertainty;
         Ok := Uncertainties_Valid (Sx, Sy, Rho, Sy_May_Be_Zero);
      end if;
   end Check;

   --  The data with zero-based arrays; Rho is zero when it was empty.
   type Data (Last : Integer) is record
      X, Y, Sx, Sy, Rho : Real_Array (0 .. Last);
   end record;

   function Make (X, Y, Sx, Sy, Rho : Real_Array) return Data;
   function Make (X, Y, Sx, Sy, Rho : Real_Array) return Data is
   begin
      return
        (Last => X'Length - 1,
         X    => Zero (X),
         Y    => Zero (Y),
         Sx   => Zero (Sx),
         Sy   => Zero (Sy),
         Rho  =>
           (if Rho'Length = 0
            then [for I in 0 .. X'Length - 1 => 0.0]
            else Zero (Rho)));
   end Make;

   function C_Of (D : Data; I : Natural) return Real
   is (D.Rho (I) * D.Sx (I) * D.Sy (I));

   function Slope_Bisector (B1, B2 : Real) return Real;
   function Slope_Bisector (B1, B2 : Real) return Real is
      Root : constant Real := Scalar.Sqrt ((1.0 + B1 * B1) * (1.0 + B2 * B2));
   begin
      goto Skip;
      <<Skip>> null;
      if B1 * B2 < 1.0 then
         return (B1 + B2) / (1.0 - B1 * B2 + Root);
      end if;
      return (B1 * B2 - 1.0 + Root) / (B1 + B2);
   end Slope_Bisector;

   function Slope_Orthogonal (B1, B2 : Real) return Real;
   function Slope_Orthogonal (B1, B2 : Real) return Real is
      Dd   : constant Real := B2 - 1.0 / B1;
      G    : constant Real := (if B1 > 0.0 then 1.0 else -1.0);
      Root : constant Real := Scalar.Sqrt (4.0 + Dd * Dd);
   begin
      if Dd * G < 0.0 then
         return 2.0 * G / (Root - G * Dd);
      end if;
      return (Dd + G * Root) / 2.0;
   end Slope_Orthogonal;

   --  The slope B and the weights W1, W2 of the chosen line.
   procedure Select_Line
     (Line : Bces_Line; B1, B2 : Real; B, W1, W2 : out Real);
   procedure Select_Line
     (Line : Bces_Line; B1, B2 : Real; B, W1, W2 : out Real) is
   begin
      case Line is
         when Y_On_X     =>
            B := B1;
            W1 := 1.0;
            W2 := 0.0;

         when X_On_Y     =>
            B := B2;
            W1 := 0.0;
            W2 := 1.0;

         when Bisector   =>
            declare
               B3 : constant Real := Slope_Bisector (B1, B2);
               Q  : constant Real :=
                 (B1 + B2) * Scalar.Sqrt ((1.0 + B1 * B1) * (1.0 + B2 * B2));
            begin
               B := B3;
               W1 := (1.0 + B2 * B2) * B3 / Q;
               W2 := (1.0 + B1 * B1) * B3 / Q;
            end;

         when Orthogonal =>
            declare
               B4 : constant Real := Slope_Orthogonal (B1, B2);
               Dd : constant Real := B2 - 1.0 / B1;
               R  : constant Real := Scalar.Sqrt (4.0 + Dd * Dd);
            begin
               B := B4;
               W1 := abs B4 / (B1 * B1 * R);
               W2 := abs B4 / R;
            end;
      end case;
   end Select_Line;

   function Fit_Line_Bces
     (X, Y, Sx, Sy, Rho : Real_Array; Line : Bces_Line) return Line_Result
   is
      Err : Fit_Error;
      Ok  : Boolean;
   begin
      Check (X, Y, Sx, Sy, Rho, 3, True, Err, Ok);
      if not Ok then
         return Fail (Err);
      end if;
      declare
         D                    : constant Data := Make (X, Y, Sx, Sy, Rho);
         N                    : constant Natural := (D.Last + 1);
         Nf                   : constant Real := Real (N);
         Sum1, Sum2, M1, M2   : Real := 0.0;
         S11, S22, S12, U, V  : Real := 0.0;
         B1, B2, A1, A2, B, A : Real := 0.0;
         W1, W2, D1, D2       : Real := 0.0;
         Need1                : constant Boolean := Line /= X_On_Y;
         Need2                : constant Boolean := Line /= Y_On_X;
      begin
         for I in 0 .. N - 1 loop
            Sum1 := Sum1 + D.X (I);
            Sum2 := Sum2 + D.Y (I);
         end loop;
         M1 := Sum1 / Nf;
         M2 := Sum2 / Nf;
         for I in 0 .. N - 1 loop
            U := D.X (I) - M1;
            V := D.Y (I) - M2;
            S11 := S11 + (U * U - D.Sx (I) * D.Sx (I));
            S22 := S22 + (V * V - D.Sy (I) * D.Sy (I));
            S12 := S12 + (U * V - C_Of (D, I));
         end loop;
         if (Need1 and then not (S11 > 0.0))
           or else (Need2 and then not (S22 > 0.0))
           or else (Need2 and then S12 = 0.0)
         then
            return Fail (F.Singular);
         end if;
         if Need1 then
            B1 := S12 / S11;
         end if;
         if Need2 then
            B2 := S22 / S12;
         end if;
         if not Finite (B1)
           or else not Finite (B2)
           or else (Line = Orthogonal and then B1 = 0.0)
         then
            return Fail (F.Singular);
         end if;
         A1 := M2 - B1 * M1;
         A2 := M2 - B2 * M1;
         Select_Line (Line, B1, B2, B, W1, W2);
         A := M2 - B * M1;
         D1 := S11 / Nf;
         D2 := S12 / Nf;
         declare
            function Xi (I : Natural) return Real;
            function Xi (I : Natural) return Real is
               Uu     : constant Real := D.X (I) - M1;
               Vv     : constant Real := D.Y (I) - M2;
               C      : constant Real := C_Of (D, I);
               T1, T2 : Real := 0.0;
            begin
               if W1 /= 0.0 then
                  T1 :=
                    (Uu
                     * (D.Y (I) - B1 * D.X (I) - A1)
                     + B1 * (D.Sx (I) * D.Sx (I))
                     - C)
                    / D1;
               end if;
               if W2 /= 0.0 then
                  T2 :=
                    (Vv
                     * (D.Y (I) - B2 * D.X (I) - A2)
                     + B2 * C
                     - D.Sy (I) * D.Sy (I))
                    / D2;
               end if;
               return W1 * T1 + W2 * T2;
            end Xi;
            function Zeta (I : Natural; Xi_I : Real) return Real
            is (D.Y (I) - B * D.X (I) - M1 * Xi_I);
            Mx, Mz, Vxx, Vzz, Vxz, K, P, Q : Real := 0.0;
            Ff, Rss, Known, Rr             : Real := 0.0;
         begin
            for I in 0 .. N - 1 loop
               K := Xi (I);
               Mx := Mx + K;
               Mz := Mz + Zeta (I, K);
            end loop;
            Mx := Mx / Nf;
            Mz := Mz / Nf;
            for I in 0 .. N - 1 loop
               K := Xi (I);
               P := K - Mx;
               Q := Zeta (I, K) - Mz;
               Vxx := Vxx + P * P;
               Vzz := Vzz + Q * Q;
               Vxz := Vxz + P * Q;
            end loop;
            Ff := 1.0 / (Nf * Nf);
            for I in 0 .. N - 1 loop
               Rr := D.Y (I) - A - B * D.X (I);
               Rss := Rss + Rr * Rr;
               Known :=
                 Known
                 + D.Sy (I) * D.Sy (I)
                 + B * B * (D.Sx (I) * D.Sx (I))
                 - 2.0 * B * C_Of (D, I);
            end loop;
            return
              (Success            => True,
               Params             => [A, B],
               Cov                => [Vzz * Ff, Vxz * Ff, Vxz * Ff, Vxx * Ff],
               Mean_X             => M1,
               Mean_Y             => M2,
               Intrinsic_Variance => Rss / Nf - Known / Nf,
               others             => <>);
         end;
      end;
   end Fit_Line_Bces;

   --  Checks of ls_check_line: two parameters, finite, scatter not negative.
   function Check_Line (Params : Real_Array; Sd : Real) return Fit_Error;
   function Check_Line (Params : Real_Array; Sd : Real) return Fit_Error is
   begin
      if Params'Length /= 2 then
         return F.Dimension_Mismatch;
      elsif not (Finite (Params (Params'First))
                 and then Finite (Params (Params'Last)))
      then
         return F.Non_Finite;
      elsif not Finite (Sd) or else Sd < 0.0 then
         return F.Invalid_Uncertainty;
      end if;
      return F.Singular;
   end Check_Line;

   function Line_Chi2
     (X, Y, Sx, Sy, Rho, Params : Real_Array; Intrinsic_Sd : Real)
      return Real_Result
   is
      Err : Fit_Error;
      Ok  : Boolean;
   begin
      Check (X, Y, Sx, Sy, Rho, 2, False, Err, Ok);
      if not Ok then
         return (Success => False, Error => Err);
      end if;
      Err := Check_Line (Params, Intrinsic_Sd);
      if Err /= F.Singular then
         return (Success => False, Error => Err);
      end if;
      declare
         D    : constant Data := Make (X, Y, Sx, Sy, Rho);
         A    : constant Real := Params (Params'First);
         B    : constant Real := Params (Params'Last);
         S    : constant Real := Intrinsic_Sd * Intrinsic_Sd;
         Chi2 : Real := 0.0;
         V, R : Real;
      begin
         for I in 0 .. D.Last loop
            V :=
              D.Sy (I)
              * D.Sy (I)
              + B * B * (D.Sx (I) * D.Sx (I))
              - 2.0 * B * C_Of (D, I)
              + S;
            R := D.Y (I) - A - B * D.X (I);
            Chi2 := Chi2 + R * R / V;
         end loop;
         return (Success => True, Value => Chi2);
      end;
   end Line_Chi2;

   function Ln_Like (D : Data; A, B, S : Real) return Real;
   function Ln_Like (D : Data; A, B, S : Real) return Real is
      Sum, V, R : Real := 0.0;
   begin
      for I in 0 .. D.Last loop
         V :=
           D.Sy (I)
           * D.Sy (I)
           + B * B * (D.Sx (I) * D.Sx (I))
           - 2.0 * B * C_Of (D, I)
           + S;
         R := D.Y (I) - A - B * D.X (I);
         Sum := Sum + (Scalar.Ln (Two_Pi * V) + R * R / V);
      end loop;
      return -0.5 * Sum;
   end Ln_Like;

   function Line_Ln_Likelihood
     (X, Y, Sx, Sy, Rho, Params : Real_Array; Intrinsic_Sd : Real)
      return Real_Result
   is
      Err : Fit_Error;
      Ok  : Boolean;
   begin
      Check (X, Y, Sx, Sy, Rho, 2, False, Err, Ok);
      if not Ok then
         return (Success => False, Error => Err);
      end if;
      Err := Check_Line (Params, Intrinsic_Sd);
      if Err /= F.Singular then
         return (Success => False, Error => Err);
      end if;
      return
        (Success => True,
         Value   =>
           Ln_Like
             (Make (X, Y, Sx, Sy, Rho),
              Params (Params'First),
              Params (Params'Last),
              Intrinsic_Sd * Intrinsic_Sd));
   end Line_Ln_Likelihood;

   --  Weighted line slope with the variance S added to every Sy**2.
   procedure Wline_Core (D : Data; S : Real; B : out Real; Ok : out Boolean);
   procedure Wline_Core (D : Data; S : Real; B : out Real; Ok : out Boolean) is
      Sw, Sxw, Syw, W, T, Stt, Sty, Xbar, Ybar : Real := 0.0;
   begin
      B := 0.0;
      for I in 0 .. D.Last loop
         W := 1.0 / (D.Sy (I) * D.Sy (I) + S);
         Sw := Sw + W;
         Sxw := Sxw + W * D.X (I);
         Syw := Syw + W * D.Y (I);
      end loop;
      Xbar := Sxw / Sw;
      Ybar := Syw / Sw;
      for I in 0 .. D.Last loop
         W := 1.0 / (D.Sy (I) * D.Sy (I) + S);
         T := D.X (I) - Xbar;
         Stt := Stt + W * T * T;
         Sty := Sty + W * T * (D.Y (I) - Ybar);
      end loop;
      Ok := Stt > 0.0 and then Finite (Stt) and then Finite (Sw);
      if Ok then
         B := Sty / Stt;
      end if;
   end Wline_Core;

   --  York fit with the variance S added to every Sy**2.
   procedure York_Core
     (D    : Data;
      S    : Real;
      Par  : out Real_Array;
      Cov  : out Real_Array;
      Chi2 : out Real;
      Err  : out Fit_Error;
      Ok   : out Boolean);
   procedure York_Core
     (D    : Data;
      S    : Real;
      Par  : out Real_Array;
      Cov  : out Real_Array;
      Chi2 : out Real;
      Err  : out Fit_Error;
      Ok   : out Boolean)
   is
      N                      : constant Natural := (D.Last + 1);
      B, Next, Xbar, Ybar, A : Real := 0.0;
      Converged              : Boolean := False;
      Haa, Hab, Hbb, Det     : Real := 0.0;

      function V_Of (I : Natural; Bb : Real) return Real
      is (D.Sy (I)
          * D.Sy (I)
          + S
          + Bb * Bb * (D.Sx (I) * D.Sx (I))
          - 2.0 * Bb * D.Rho (I) * (D.Sx (I) * D.Sy (I)));

      procedure Means (Bb : Real; Xb, Yb : out Real);
      procedure Means (Bb : Real; Xb, Yb : out Real) is
         Sw, Swx, Swy, W : Real := 0.0;
      begin
         for I in 0 .. N - 1 loop
            W := 1.0 / V_Of (I, Bb);
            Sw := Sw + W;
            Swx := Swx + W * D.X (I);
            Swy := Swy + W * D.Y (I);
         end loop;
         Xb := Swx / Sw;
         Yb := Swy / Sw;
      end Means;

      function Next_Slope (Bb : Real) return Real;
      function Next_Slope (Bb : Real) return Real is
         Xb, Yb, Num, Den, W, U, V, Res, C, Beta : Real;
      begin
         Means (Bb, Xb, Yb);
         Num := 0.0;
         Den := 0.0;
         for I in 0 .. N - 1 loop
            W := 1.0 / V_Of (I, Bb);
            U := D.X (I) - Xb;
            V := D.Y (I) - Yb;
            Res := V - Bb * U;
            C :=
              Bb * (D.Sx (I) * D.Sx (I)) - D.Rho (I) * (D.Sx (I) * D.Sy (I));
            Beta := U + W * Res * C;
            Num := Num + W * Beta * V;
            Den := Den + W * Beta * U;
         end loop;
         return Num / Den;
      end Next_Slope;
   begin
      Par := [0.0, 0.0];
      Cov := [0.0, 0.0, 0.0, 0.0];
      Chi2 := 0.0;
      Err := F.Singular;
      Wline_Core (D, S, B, Ok);
      if not Ok then
         return;
      end if;
      Ok := False;
      for Step in 1 .. Max_Iter loop
         Next := Next_Slope (B);
         if not Finite (Next) then
            return;
         end if;
         Converged := abs (Next - B) <= Tol * (abs Next + abs B);
         B := Next;
         exit when Converged;
      end loop;
      if not Converged then
         Err := F.No_Convergence;
         return;
      end if;
      Means (B, Xbar, Ybar);
      A := Ybar - B * Xbar;
      for I in 0 .. N - 1 loop
         declare
            W   : constant Real := 1.0 / V_Of (I, B);
            R   : constant Real := D.Y (I) - A - B * D.X (I);
            Sxx : constant Real := D.Sx (I) * D.Sx (I);
            Dv  : constant Real :=
              2.0 * B * Sxx - 2.0 * D.Rho (I) * (D.Sx (I) * D.Sy (I));
            Ddv : constant Real := 2.0 * Sxx;
         begin
            Chi2 := Chi2 + R * R * W;
            Haa := Haa + 2.0 * W;
            Hab := Hab + 2.0 * (W * D.X (I) + Dv * W * W * R);
            Hbb :=
              Hbb
              + 2.0 * W * (D.X (I) * D.X (I))
              + 4.0 * Dv * W * W * (D.X (I) * R)
              + W * W * (R * R) * (2.0 * Dv * Dv * W - Ddv);
         end;
      end loop;
      Det := Haa * Hbb - Hab * Hab;
      if not (Det > 0.0 and then Haa > 0.0 and then Finite (Det)) then
         return;
      end if;
      Par := [A, B];
      Cov :=
        [2.0 * Hbb / Det, -2.0 * Hab / Det, -2.0 * Hab / Det, 2.0 * Haa / Det];
      Ok := True;
   end York_Core;

   function Fit_Line_Scatter
     (X, Y, Sx, Sy, Rho : Real_Array) return Line_Result
   is
      Err : Fit_Error;
      Ok  : Boolean;
   begin
      Check (X, Y, Sx, Sy, Rho, 3, False, Err, Ok);
      if not Ok then
         return Fail (Err);
      end if;
      return Line_Scatter_At_Chi2 (X, Y, Sx, Sy, Rho, Real (X'Length - 2));
   end Fit_Line_Scatter;

   function Line_Scatter_At_Chi2
     (X, Y, Sx, Sy, Rho : Real_Array; Target_Chi2 : Real) return Line_Result
   is
      Err : Fit_Error;
      Ok  : Boolean;
   begin
      Check (X, Y, Sx, Sy, Rho, 3, False, Err, Ok);
      if not Ok then
         return Fail (Err);
      elsif not (Finite (Target_Chi2) and then Target_Chi2 > 0.0) then
         return Fail (F.Invalid_Uncertainty);
      end if;
      declare
         D                  : constant Data := Make (X, Y, Sx, Sy, Rho);
         N                  : constant Natural := (D.Last + 1);
         Nf                 : constant Real := Real (N);
         Par                : Real_Array (1 .. 2);
         Cov                : Real_Array (1 .. 4);
         Chi0, Chi2         : Real;
         Sumx, Sumy, Xm, Ym : Real := 0.0;
         Sxx, Sxy, Bo, Rss  : Real := 0.0;
         Lo, Hi, Mid, M     : Real := 0.0;
         Rel_Tol            : constant Real := 1.0e-15;
         Scratch            : Real_Array (1 .. 4);
         Scratch2           : Real_Array (1 .. 2);
      begin
         York_Core (D, 0.0, Par, Cov, Chi0, Err, Ok);
         if not Ok then
            return Fail (Err);
         end if;
         if Chi0 <= Target_Chi2 then
            return
              (Success      => True,
               Params       => Par,
               Cov          => Cov,
               Intrinsic_Sd => 0.0,
               Chi2         => Chi0,
               Dof          => N - 2,
               others       => <>);
         end if;
         for I in 0 .. N - 1 loop
            Sumx := Sumx + D.X (I);
            Sumy := Sumy + D.Y (I);
         end loop;
         Xm := Sumx / Nf;
         Ym := Sumy / Nf;
         for I in 0 .. N - 1 loop
            Sxx := Sxx + (D.X (I) - Xm) * (D.X (I) - Xm);
            Sxy := Sxy + (D.X (I) - Xm) * (D.Y (I) - Ym);
         end loop;
         if not (Sxx > 0.0) then
            return Fail (F.Singular);
         end if;
         Bo := Sxy / Sxx;
         for I in 0 .. N - 1 loop
            Rss :=
              Rss
              + (D.Y (I) - Ym - Bo * (D.X (I) - Xm))
                * (D.Y (I) - Ym - Bo * (D.X (I) - Xm));
         end loop;
         Lo := 0.0;
         Hi := Rss / Target_Chi2;
         for Step in 1 .. 200 loop
            exit when Hi - Lo <= Rel_Tol * Hi;
            Mid := (Lo + Hi) / 2.0;
            York_Core (D, Mid, Scratch2, Scratch, M, Err, Ok);
            if not Ok then
               return Fail (Err);
            end if;
            if M <= Target_Chi2 then
               Hi := Mid;
            else
               Lo := Mid;
            end if;
         end loop;
         York_Core (D, Hi, Par, Cov, Chi2, Err, Ok);
         if not Ok then
            return Fail (Err);
         end if;
         return
           (Success      => True,
            Params       => Par,
            Cov          => Cov,
            Intrinsic_Sd => Scalar.Sqrt (Hi),
            Chi2         => Chi2,
            Dof          => N - 2,
            others       => <>);
      end;
   end Line_Scatter_At_Chi2;

   type Mat3 is array (0 .. 2, 0 .. 2) of Real;
   type Vec3 is array (0 .. 2) of Real;

   --  Gauss-Jordan inverse of the leading K by K block, with pivoting.
   procedure Invert (M : Mat3; K : Natural; Inv : out Mat3; Ok : out Boolean);
   procedure Invert (M : Mat3; K : Natural; Inv : out Mat3; Ok : out Boolean)
   is
      A    : Mat3 := M;
      P    : Natural;
      Dd   : Real;
      Fct  : Real;
      Swap : Real;
   begin
      Inv := [others => [others => 0.0]];
      for I in 0 .. K - 1 loop
         Inv (I, I) := 1.0;
      end loop;
      Ok := False;
      for C in 0 .. K - 1 loop
         P := C;
         for R in C + 1 .. K - 1 loop
            if abs A (R, C) > abs A (P, C) then
               P := R;
            end if;
         end loop;
         if not (abs A (P, C) > 0.0 and then Finite (A (P, C))) then
            return;
         end if;
         for J in 0 .. 2 loop
            Swap := A (C, J);
            A (C, J) := A (P, J);
            A (P, J) := Swap;
            Swap := Inv (C, J);
            Inv (C, J) := Inv (P, J);
            Inv (P, J) := Swap;
         end loop;
         Dd := A (C, C);
         for J in 0 .. K - 1 loop
            A (C, J) := A (C, J) / Dd;
            Inv (C, J) := Inv (C, J) / Dd;
         end loop;
         for R in 0 .. K - 1 loop
            if R /= C then
               Fct := A (R, C);
               for J in 0 .. K - 1 loop
                  A (R, J) := A (R, J) - Fct * A (C, J);
                  Inv (R, J) := Inv (R, J) - Fct * Inv (C, J);
               end loop;
            end if;
         end loop;
      end loop;
      Ok := True;
   end Invert;

   function Fit_Line_Scatter_Ml
     (X, Y, Sx, Sy, Rho : Real_Array) return Line_Result
   is
      Err : Fit_Error;
      Ok  : Boolean;
   begin
      Check (X, Y, Sx, Sy, Rho, 4, False, Err, Ok);
      if not Ok then
         return Fail (Err);
      end if;
      declare
         D        : constant Data := Make (X, Y, Sx, Sy, Rho);
         N        : constant Natural := (D.Last + 1);
         Nf       : constant Real := Real (N);
         Sumx, Xm : Real := 0.0;
         Start    : constant Line_Result :=
           Line_Scatter_At_Chi2 (X, Y, Sx, Sy, Rho, Nf - 2.0);
         P        : Vec3;

         function Xc (I : Natural) return Real
         is (D.X (I) - Xm);

         function V_At (Q : Vec3; I : Natural) return Real
         is (D.Sy (I)
             * D.Sy (I)
             + Q (1) * Q (1) * (D.Sx (I) * D.Sx (I))
             - 2.0 * Q (1) * C_Of (D, I)
             + Q (2));

         function Ll (Q : Vec3) return Real;
         function Ll (Q : Vec3) return Real is
            Sum, V, R : Real := 0.0;
         begin
            for I in 0 .. N - 1 loop
               V := V_At (Q, I);
               R := D.Y (I) - Q (0) - Q (1) * Xc (I);
               Sum := Sum + (Scalar.Ln (Two_Pi * V) + R * R / V);
            end loop;
            return -0.5 * Sum;
         end Ll;

         --  Adds the information matrix entries of point I to M.
         procedure Info (M : in out Mat3; I : Natural; V, R, Dd, U : out Real);
         procedure Info (M : in out Mat3; I : Natural; V, R, Dd, U : out Real)
         is
         begin
            V := V_At (P, I);
            R := D.Y (I) - P (0) - P (1) * Xc (I);
            Dd := 2.0 * (P (1) * (D.Sx (I) * D.Sx (I)) - C_Of (D, I));
            U := Xc (I);
            M (0, 0) := M (0, 0) + 1.0 / V;
            M (0, 1) := M (0, 1) + U / V;
            M (1, 1) := M (1, 1) + (U * U / V + Dd * Dd / (2.0 * (V * V)));
            M (1, 2) := M (1, 2) + Dd / (2.0 * (V * V));
            M (2, 2) := M (2, 2) + 0.5 / (V * V);
         end Info;

         Cur, Newton_Tol : Real;
         Converged       : Boolean := False;
         G, Step         : Vec3;
         M, Inv, Full    : Mat3;
         K               : Natural;
         V, R, Dd, U     : Real;
         Small, Moved    : Boolean;
         T, L            : Real;
         Q               : Vec3;

         --  Backtracking line search from P along Step; sets Moved.
         procedure Search_Step;
         procedure Search_Step is
         begin
            T := 1.0;
            Moved := False;
            for Half in 1 .. 60 loop
               Q :=
                 [P (0) + T * Step (0),
                  P (1) + T * Step (1),
                  P (2) + T * Step (2)];
               if Q (2) < 0.0 then
                  Q (2) := 0.0;
               end if;
               L := Ll (Q);
               if Finite (L)
                 and then L >= Cur - 8.0 * Eps_64 * Real'Max (abs Cur, 1.0)
               then
                  P := Q;
                  Cur := L;
                  Moved := True;
                  exit;
               end if;
               T := T * 0.5;
            end loop;
         end Search_Step;

         --  True when each used component of Step is below the tolerance.
         function Step_Is_Small return Boolean;
         function Step_Is_Small return Boolean is
            Result : Boolean := True;
         begin
            for I in 0 .. K - 1 loop
               if not (abs Step (I)
                       <= Newton_Tol * Scalar.Sqrt (abs Inv (I, I)))
               then
                  Result := False;
               end if;
            end loop;
            return Result;
         end Step_Is_Small;
      begin
         if not Start.Success then
            return Start;
         end if;
         for I in 0 .. N - 1 loop
            Sumx := Sumx + D.X (I);
         end loop;
         Xm := Sumx / Nf;
         P :=
           [Start.Params (1) + Start.Params (2) * Xm,
            Start.Params (2),
            Start.Intrinsic_Sd * Start.Intrinsic_Sd];
         Cur := Ll (P);
         Newton_Tol := 1.0e-9;
         for Iter in 1 .. 200 loop
            G := [others => 0.0];
            M := [others => [others => 0.0]];
            for I in 0 .. N - 1 loop
               Info (M, I, V, R, Dd, U);
               G (0) := G (0) + R / V;
               G (1) :=
                 G (1)
                 + U * R / V
                 - Dd / (2.0 * V)
                 + R * R * Dd / (2.0 * (V * V));
               G (2) := G (2) + 0.5 * (R * R / (V * V) - 1.0 / V);
            end loop;
            M (1, 0) := M (0, 1);
            M (2, 1) := M (1, 2);
            Invert (M, 3, Full, Ok);
            if not Ok then
               return Fail (F.Singular);
            end if;
            Inv := Full;
            K := 3;
            if P (2) = 0.0 and then G (2) <= 0.0 then
               Invert (M, 2, Inv, Ok);
               if not Ok then
                  return Fail (F.Singular);
               end if;
               K := 2;
            end if;
            Step := [others => 0.0];
            for I in 0 .. K - 1 loop
               for J in 0 .. K - 1 loop
                  Step (I) := Step (I) + Inv (I, J) * G (J);
               end loop;
            end loop;
            Small := Step_Is_Small;
            Search_Step;
            if Small or else not Moved then
               Converged := True;
               exit;
            end if;
         end loop;
         if not Converged then
            return Fail (F.No_Convergence);
         end if;
         M := [others => [others => 0.0]];
         for I in 0 .. N - 1 loop
            Info (M, I, V, R, Dd, U);
         end loop;
         M (1, 0) := M (0, 1);
         M (2, 1) := M (1, 2);
         Invert (M, 3, Inv, Ok);
         if not Ok then
            return Fail (F.Singular);
         end if;
         declare
            Va     : constant Real := Inv (0, 0);
            Cab    : constant Real := Inv (0, 1);
            Vb     : constant Real := Inv (1, 1);
            A_Out  : constant Real := P (0) - P (1) * Xm;
            B_Out  : constant Real := P (1);
            Var_A  : constant Real := Va - 2.0 * Xm * Cab + Xm * Xm * Vb;
            Cov_Ab : constant Real := Cab - Xm * Vb;
            S      : constant Real := P (2);
         begin
            return
              (Success            => True,
               Params             => [A_Out, B_Out],
               Cov                => [Var_A, Cov_Ab, Cov_Ab, Vb],
               Intrinsic_Sd       => Scalar.Sqrt (S),
               Intrinsic_Variance => S,
               Ln_Likelihood      => Ln_Like (D, A_Out, B_Out, S),
               Variance_Sd        =>
                 (if S > 0.0 then Scalar.Sqrt (Inv (2, 2)) else 0.0),
               Has_Variance_Sd    => S > 0.0,
               others             => <>);
         end;
      end;
   end Fit_Line_Scatter_Ml;

   --  The generator of Numbers.MC (xoshiro256**, Box-Muller), same stream.
   type Words is array (1 .. 4) of Unsigned_64;
   type Generator is record
      S         : Words;
      Has_Spare : Boolean := False;
      Spare     : Real := 0.0;
   end record;
   function Init (Seed : Unsigned_64) return Generator;
   function Init (Seed : Unsigned_64) return Generator is
      State : Unsigned_64 := Seed;
      Z     : Unsigned_64;
      R     : Generator := (S => [others => 0], others => <>);
   begin
      for I in R.S'Range loop
         State := State + 16#9E37_79B9_7F4A_7C15#;
         Z := State;
         Z := (Z xor Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
         Z := (Z xor Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
         R.S (I) := Z xor Shift_Right (Z, 31);
      end loop;
      return R;
   end Init;
   function Uniform (R : in out Generator) return Real;
   function Uniform (R : in out Generator) return Real is
      Result : constant Unsigned_64 := Rotate_Left (R.S (2) * 5, 7) * 9;
      T      : constant Unsigned_64 := Shift_Left (R.S (2), 17);
   begin
      R.S (3) := R.S (3) xor R.S (1);
      R.S (4) := R.S (4) xor R.S (2);
      R.S (2) := R.S (2) xor R.S (3);
      R.S (1) := R.S (1) xor R.S (4);
      R.S (3) := R.S (3) xor T;
      R.S (4) := Rotate_Left (R.S (4), 45);
      return
        Real
          (Long_Float (Shift_Right (Result, 11) + 1)
           / 9_007_199_254_740_992.0);
   end Uniform;
   function Normal (R : in out Generator) return Real;
   function Normal (R : in out Generator) return Real is
   begin
      if R.Has_Spare then
         R.Has_Spare := False;
         return R.Spare;
      end if;
      declare
         U    : constant Real := Uniform (R);
         V    : constant Real := Uniform (R);
         Pair : constant Math.Real_Pair := Math.Box_Muller (U, V);
      begin
         R.Spare := Pair.Second;
         R.Has_Spare := True;
         return Pair.First;
      end;
   end Normal;

   function Ln_U (R : in out Generator) return Real;
   function Ln_U (R : in out Generator) return Real
   is (Scalar.Ln (Uniform (R)));

   function Chi2_Draw (R : in out Generator; M : Natural) return Real;
   function Chi2_Draw (R : in out Generator; M : Natural) return Real is
      S, Z, Out_V : Real := 0.0;
   begin
      for K in 1 .. M / 2 loop
         S := S + Ln_U (R);
      end loop;
      Out_V := -2.0 * S;
      if M mod 2 = 1 then
         Z := Normal (R);
         Out_V := Out_V + Z * Z;
      end if;
      return Out_V;
   end Chi2_Draw;

   function Gamma_Int (R : in out Generator; J : Natural) return Real;
   function Gamma_Int (R : in out Generator; J : Natural) return Real is
      S : Real := 0.0;
   begin
      for K in 1 .. J loop
         S := S + Ln_U (R);
      end loop;
      return -S;
   end Gamma_Int;

   function Truncated_Below (R : in out Generator; T : Real) return Real;
   function Truncated_Below (R : in out Generator; T : Real) return Real is
      Z, H, G, V, U2 : Real;
   begin
      if T >= 0.0 then
         loop
            Z := Normal (R);
            if Z < T then
               return Z;
            end if;
         end loop;
      end if;
      H := -T;
      G := (H + Scalar.Sqrt (H * H + 4.0)) / 2.0;
      loop
         V := H - Ln_U (R) / G;
         U2 := Uniform (R);
         if U2 <= Scalar.Exp (-(V - G) * (V - G) / 2.0) then
            return -V;
         end if;
      end loop;
   end Truncated_Below;

   function Bayes_Fail (E : Fit_Error) return Bayes_Result
   is (Success => False, Chain_Len => 0, Error => E);

   function Sum_Sq (A, B : Real_Array; Ma, Mb : Real) return Real;
   function Sum_Sq (A, B : Real_Array; Ma, Mb : Real) return Real is
      Sum : Real := 0.0;
   begin
      for I in A'Range loop
         Sum := Sum + (A (I) - Ma) * (B (I) - Mb);
      end loop;
      return Sum;
   end Sum_Sq;

   function Rss_Of (X, Y : Real_Array; Alpha, Beta : Real) return Real;
   function Rss_Of (X, Y : Real_Array; Alpha, Beta : Real) return Real is
      Sum, R : Real := 0.0;
   begin
      for I in X'Range loop
         R := Y (I) - Alpha - Beta * X (I);
         Sum := Sum + R * R;
      end loop;
      return Sum;
   end Rss_Of;

   --  Upper limits need a positive Sy and no correlation.
   function Limits_Valid
     (Sy, Rho : Real_Array; Upper_Limit : Bool_Array) return Boolean;
   function Limits_Valid
     (Sy, Rho : Real_Array; Upper_Limit : Bool_Array) return Boolean is
   begin
      if Upper_Limit'Length = 0 then
         return True;
      end if;
      for I in 0 .. Sy'Length - 1 loop
         if Upper_Limit (Upper_Limit'First + I)
           and then (Sy (Sy'First + I) <= 0.0
                     or else (Rho'Length /= 0
                              and then Rho (Rho'First + I) /= 0.0))
         then
            return False;
         end if;
      end loop;
      return True;
   end Limits_Valid;

   --  The number of points that are not upper limits.
   function Free_Points (N : Natural; Upper_Limit : Bool_Array) return Natural;
   function Free_Points (N : Natural; Upper_Limit : Bool_Array) return Natural
   is
      Free : Natural := 0;
   begin
      for I in 0 .. N - 1 loop
         if Upper_Limit'Length = 0
           or else not Upper_Limit (Upper_Limit'First + I)
         then
            Free := Free + 1;
         end if;
      end loop;
      return Free;
   end Free_Points;

   --  Checks of the Bayesian fit input; Err names the first failure.
   function Bayes_Input_Ok
     (X, Y, Sx, Sy, Rho : Real_Array;
      Upper_Limit       : Bool_Array;
      Options           : Bayes_Options;
      Err               : out Fit_Error) return Boolean;
   function Bayes_Input_Ok
     (X, Y, Sx, Sy, Rho : Real_Array;
      Upper_Limit       : Bool_Array;
      Options           : Bayes_Options;
      Err               : out Fit_Error) return Boolean
   is
      N : constant Natural := X'Length;

   begin
      Err := F.Singular;
      if Y'Length /= N
        or else Sx'Length /= N
        or else Sy'Length /= N
        or else (Rho'Length /= 0 and then Rho'Length /= N)
        or else (Upper_Limit'Length /= 0 and then Upper_Limit'Length /= N)
      then
         Err := F.Dimension_Mismatch;
         return False;
      end if;
      if Free_Points (N, Upper_Limit) < 5 then
         Err := F.Too_Few_Points;
         return False;
      elsif not (All_Finite (X)
                 and then All_Finite (Y)
                 and then All_Finite (Sx)
                 and then All_Finite (Sy))
      then
         Err := F.Non_Finite;
         return False;
      end if;
      if not Uncertainties_Valid (Sx, Sy, Rho, True)
        or else not Limits_Valid (Sy, Rho, Upper_Limit)
      then
         Err := F.Invalid_Uncertainty;
         return False;
      end if;
      if Options.Components <= 0
        or else Options.Thin <= 0
        or else Options.Samples < 2
        or else Options.Burn_In < 0
      then
         Err := F.No_Degrees_Of_Freedom;
         return False;
      end if;
      return True;
   end Bayes_Input_Ok;

   function Fit_Line_Bayes
     (X, Y, Sx, Sy, Rho : Real_Array;
      Upper_Limit       : Bool_Array;
      Options           : Bayes_Options := (others => <>)) return Bayes_Result
   is
      N : constant Natural := X'Length;

      function Limit (I : Natural) return Boolean
      is (Upper_Limit'Length /= 0
          and then Upper_Limit (Upper_Limit'First + I));

      Input_Err : Fit_Error;
   begin
      if not Bayes_Input_Ok
               (X, Y, Sx, Sy, Rho, Upper_Limit, Options, Input_Err)
      then
         return Bayes_Fail (Input_Err);
      end if;
      declare
         D                                         : constant Data :=
           Make (X, Y, Sx, Sy, Rho);
         Kk                                        : constant Natural :=
           Options.Components;
         Nf                                        : constant Real := Real (N);
         Kf                                        : constant Real :=
           Real (Kk);
         Xs                                        : Real_Array renames D.X;
         Sxs                                       : Real_Array renames D.Sx;
         Sys                                       : Real_Array renames D.Sy;
         Yv                                        : Real_Array := D.Y;
         Xi                                        : Real_Array := D.X;
         Eta                                       : Real_Array := D.Y;
         type Nat_Array is array (Natural range <>) of Natural;
         Lab                                       : Nat_Array (0 .. N - 1);
         Pw, Mu, Tau2, Sumxi, Lw, Ss               : Real_Array (0 .. Kk - 1);
         Nk                                        : Nat_Array (0 .. Kk - 1);
         Sumx, Sumy, Mx, My, Sxx0, Cxy0            : Real := 0.0;
         Alpha, Beta, Sigma2, Rss, V0, Mu0, U2, W2 : Real := 0.0;
         Rng                                       : Generator :=
           Init (Options.Seed);
         Total                                     : constant Natural :=
           Options.Burn_In + Options.Samples * Options.Thin;
         Chain                                     :
           Real_Array (1 .. 3 * Options.Samples) := [others => 0.0];
         Kept                                      : Natural := 0;
         --  Running moments: count, means and sums of squares.
         Mk, Ma, Mb, Ms, Saa, Sab, Sbb, Sss        : Real := 0.0;

         procedure Step_Limits;
         procedure Step_Limits is
         begin
            for I in 0 .. N - 1 loop
               if Limit (I) then
                  declare
                     T : constant Real := (D.Y (I) - Eta (I)) / Sys (I);
                     Z : constant Real := Truncated_Below (Rng, T);
                  begin
                     Yv (I) := Eta (I) + Sys (I) * Z;
                  end;
               end if;
            end loop;
         end Step_Limits;

         procedure Step_Xi;
         procedure Step_Xi is
         begin
            for I in 0 .. N - 1 loop
               if Sxs (I) = 0.0 then
                  Xi (I) := Xs (I);
               else
                  declare
                     K    : constant Natural := Lab (I);
                     Sxy  : constant Real := D.Rho (I) * Sxs (I) * Sys (I);
                     Om   : constant Real := 1.0 - D.Rho (I) * D.Rho (I);
                     Px   : constant Real := 1.0 / (Sxs (I) * Sxs (I) * Om);
                     Xhat : Real := Xs (I);
                     S, M : Real;
                     Z    : Real;
                  begin
                     if Sys (I) > 0.0 then
                        Xhat :=
                          Xs (I)
                          + Sxy / (Sys (I) * Sys (I)) * (Eta (I) - Yv (I));
                     end if;
                     S := 1.0 / (Px + Beta * Beta / Sigma2 + 1.0 / Tau2 (K));
                     M :=
                       S
                       * (Xhat
                          * Px
                          + Beta * (Eta (I) - Alpha) / Sigma2
                          + Mu (K) / Tau2 (K));
                     Z := Normal (Rng);
                     Xi (I) := M + Scalar.Sqrt (S) * Z;
                  end;
               end if;
            end loop;
         end Step_Xi;

         procedure Step_Eta;
         procedure Step_Eta is
         begin
            for I in 0 .. N - 1 loop
               if Sys (I) = 0.0 then
                  Eta (I) := Yv (I);
               else
                  declare
                     Sxy     : constant Real := D.Rho (I) * Sxs (I) * Sys (I);
                     Om      : constant Real := 1.0 - D.Rho (I) * D.Rho (I);
                     Py      : constant Real := 1.0 / (Sys (I) * Sys (I) * Om);
                     Shift   : Real := 0.0;
                     E, M, Z : Real;
                  begin
                     if Sxs (I) > 0.0 then
                        Shift := Sxy * (Xi (I) - Xs (I)) / (Sxs (I) * Sxs (I));
                     end if;
                     E := 1.0 / (Py + 1.0 / Sigma2);
                     M :=
                       E
                       * ((Yv (I) + Shift)
                          * Py
                          + (Alpha + Beta * Xi (I)) / Sigma2);
                     Z := Normal (Rng);
                     Eta (I) := M + Scalar.Sqrt (E) * Z;
                  end;
               end if;
            end loop;
         end Step_Eta;

         procedure Step_Labels;
         procedure Step_Labels is
         begin
            for I in 0 .. N - 1 loop
               declare
                  Best        : Real := Real'First;
                  Tot, Cum, U : Real := 0.0;
                  Pick        : Natural := Kk - 1;
                  Dx          : Real;
               begin
                  for K in 0 .. Kk - 1 loop
                     Dx := Xi (I) - Mu (K);
                     Lw (K) :=
                       Scalar.Ln (Pw (K))
                       - 0.5 * Scalar.Ln (Tau2 (K))
                       - 0.5 * Dx * Dx / Tau2 (K);
                     Best := Real'Max (Best, Lw (K));
                  end loop;
                  for K in 0 .. Kk - 1 loop
                     Lw (K) := Scalar.Exp (Lw (K) - Best);
                     Tot := Tot + Lw (K);
                  end loop;
                  U := Uniform (Rng);
                  for K in 0 .. Kk - 1 loop
                     Cum := Cum + Lw (K) / Tot;
                     if Cum >= U then
                        Pick := K;
                        exit;
                     end if;
                  end loop;
                  Lab (I) := Pick;
               end;
            end loop;
         end Step_Labels;

         procedure Step_Sigma2;
         procedure Step_Sigma2 is
         begin
            declare
               Rss_Now : constant Real := Rss_Of (Xi, Eta, Alpha, Beta);
               Draw    : constant Real := Chi2_Draw (Rng, N - 2);
            begin
               Sigma2 := Rss_Now / Draw;
            end;
         end Step_Sigma2;

         procedure Step_Mixture;
         procedure Step_Mixture is
         begin
            for K in 0 .. Kk - 1 loop
               Nk (K) := 0;
               Sumxi (K) := 0.0;
               Ss (K) := 0.0;
            end loop;
            for I in 0 .. N - 1 loop
               Nk (Lab (I)) := Nk (Lab (I)) + 1;
               Sumxi (Lab (I)) := Sumxi (Lab (I)) + Xi (I);
            end loop;
            declare
               Gsum, Sm, Mh, Z, Dg : Real := 0.0;
            begin
               for K in 0 .. Kk - 1 loop
                  Pw (K) := Gamma_Int (Rng, Nk (K) + 1);
                  Gsum := Gsum + Pw (K);
               end loop;
               for K in 0 .. Kk - 1 loop
                  Pw (K) := Pw (K) / Gsum;
               end loop;
               for K in 0 .. Kk - 1 loop
                  Sm := 1.0 / (1.0 / U2 + Real (Nk (K)) / Tau2 (K));
                  Mh := Sm * (Mu0 / U2 + Sumxi (K) / Tau2 (K));
                  Z := Normal (Rng);
                  Mu (K) := Mh + Scalar.Sqrt (Sm) * Z;
               end loop;
               for I in 0 .. N - 1 loop
                  Ss (Lab (I)) :=
                    Ss (Lab (I))
                    + (Xi (I) - Mu (Lab (I))) * (Xi (I) - Mu (Lab (I)));
               end loop;
               for K in 0 .. Kk - 1 loop
                  Dg := Chi2_Draw (Rng, Nk (K) + 1);
                  Tau2 (K) := (W2 + Ss (K)) / Dg;
               end loop;
            end;
         end Step_Mixture;

         procedure Step_Hyper;
         procedure Step_Hyper is
         begin
            declare
               Smu, Dev, Rate, Z, Dg : Real := 0.0;
            begin
               for M of Mu loop
                  Smu := Smu + M;
               end loop;
               Z := Normal (Rng);
               Mu0 := Smu / Kf + Scalar.Sqrt (U2 / Kf) * Z;
               for M of Mu loop
                  Dev := Dev + (M - Mu0) * (M - Mu0);
               end loop;
               Dg := Chi2_Draw (Rng, Kk + 1);
               U2 := (W2 + Dev) / Dg;
               Rate := 1.0 / U2;
               for T of Tau2 loop
                  Rate := Rate + 1.0 / T;
               end loop;
               Dg := Chi2_Draw (Rng, Kk + 3);
               W2 := Dg / Rate;
            end;
         end Step_Hyper;

         function Step_Regression return Boolean;
         function Step_Regression return Boolean is
         begin
            declare
               Sxi, Seta, Mxi, Meta, Sxx, Sxe, Z : Real := 0.0;
            begin
               for I in 0 .. N - 1 loop
                  Sxi := Sxi + Xi (I);
                  Seta := Seta + Eta (I);
               end loop;
               Mxi := Sxi / Nf;
               Meta := Seta / Nf;
               Sxx := Sum_Sq (Xi, Xi, Mxi, Mxi);
               if Sxx <= 0.0 or else Sxx /= Sxx then
                  return False;
               end if;
               Sxe := Sum_Sq (Xi, Eta, Mxi, Meta);
               Z := Normal (Rng);
               Beta := Sxe / Sxx + Scalar.Sqrt (Sigma2 / Sxx) * Z;
               Z := Normal (Rng);
               Alpha := (Meta + Scalar.Sqrt (Sigma2 / Nf) * Z) - Beta * Mxi;
            end;
            return True;
         end Step_Regression;

         function Is_Healthy return Boolean;
         function Is_Healthy return Boolean is
         begin
            declare
               Result : Boolean :=
                 Finite (Alpha)
                 and then Finite (Beta)
                 and then Finite (Sigma2)
                 and then Sigma2 > 0.0
                 and then Finite (Mu0)
                 and then Finite (U2)
                 and then Finite (W2);
            begin
               for P of Pw loop
                  Result := Result and then Finite (P);
               end loop;
               for T of Tau2 loop
                  Result := Result and then Finite (T) and then T > 0.0;
               end loop;
               return Result;
            end;
         end Is_Healthy;

         procedure Record_Sample (Sweep : Natural);
         procedure Record_Sample (Sweep : Natural) is
         begin
            if Sweep >= Options.Burn_In
              and then (Sweep - Options.Burn_In + 1) mod Options.Thin = 0
            then
               declare
                  Da, Db, Ds, Sg : Real;
               begin
                  Chain (3 * Kept + 1) := Alpha;
                  Chain (3 * Kept + 2) := Beta;
                  Chain (3 * Kept + 3) := Sigma2;
                  Sg := Scalar.Sqrt (Sigma2);
                  Mk := Mk + 1.0;
                  Da := Alpha - Ma;
                  Db := Beta - Mb;
                  Ds := Sg - Ms;
                  Ma := Ma + Da / Mk;
                  Mb := Mb + Db / Mk;
                  Ms := Ms + Ds / Mk;
                  Saa := Saa + Da * (Alpha - Ma);
                  Sab := Sab + Da * (Beta - Mb);
                  Sbb := Sbb + Db * (Beta - Mb);
                  Sss := Sss + Ds * (Sg - Ms);
                  Kept := Kept + 1;
               end;
            end if;
         end Record_Sample;
      begin
         for I in 0 .. N - 1 loop
            Sumx := Sumx + Xs (I);
            Sumy := Sumy + Yv (I);
         end loop;
         Mx := Sumx / Nf;
         My := Sumy / Nf;
         Sxx0 := Sum_Sq (Xs, Xs, Mx, Mx);
         Cxy0 := Sum_Sq (Xs, Yv, Mx, My);
         if Sxx0 <= 0.0 or else Sxx0 /= Sxx0 then
            return Bayes_Fail (F.Singular);
         end if;
         Beta := Cxy0 / Sxx0;
         Alpha := My - Beta * Mx;
         Rss := Rss_Of (Xs, Yv, Alpha, Beta);
         Sigma2 := Rss / (Nf - 2.0);
         if Sigma2 <= 0.0 then
            declare
               T : Real := 0.0;
            begin
               for S of Sys loop
                  T := T + S * S;
               end loop;
               Sigma2 := T / Nf;
            end;
         end if;
         if Sigma2 <= 0.0 or else Sigma2 /= Sigma2 then
            return Bayes_Fail (F.Singular);
         end if;
         V0 := Sxx0 / Nf;
         Mu0 := Mx;
         U2 := V0;
         W2 := V0;
         for I in Lab'Range loop
            Lab (I) := I mod Kk;
         end loop;
         for K in 0 .. Kk - 1 loop
            Pw (K) := 1.0 / Kf;
            Mu (K) := Mx;
            Tau2 (K) := V0;
         end loop;
         for Sweep in 0 .. Total - 1 loop
            Step_Limits;
            Step_Xi;
            Step_Eta;
            Step_Labels;
            if not Step_Regression then
               return Bayes_Fail (F.Singular);
            end if;
            Step_Sigma2;
            Step_Mixture;
            Step_Hyper;
            if not Is_Healthy then
               return Bayes_Fail (F.Singular);
            end if;
            Record_Sample (Sweep);
         end loop;
         declare
            Dn : constant Real := Mk - 1.0;
         begin
            return
              (Success      => True,
               Chain_Len    => 3 * Options.Samples,
               Params       => [Ma, Mb],
               Cov          => [Saa / Dn, Sab / Dn, Sab / Dn, Sbb / Dn],
               Scatter_Mean => Ms,
               Scatter_Sd   => Scalar.Sqrt (Sss / Dn),
               Samples      => Kept,
               Chain        => Chain);
         end;
      end;
   end Fit_Line_Bayes;
end Ricemath_Uncertain.Numbers.Line_Scatter;
