--  Native floating-point arithmetic cannot be proved in SPARK.

generic
package Ricemath_Uncertain.Numbers.Ratio with SPARK_Mode => Off is
   --  The shape of a ratio interval; the names are those of the Rust enum.
   type Ratio_Kind is (Bounded, Outside, At_Most, At_Least, Unlimited);
   type Ratio_Error is
     (Non_Finite,
      Negative_Std_Dev,
      Invalid_Correlation,
      Invalid_Factor,
      Zero_Denominator);
   --  A limit that does not exist has no component: the variant of the kind
   --  holds only the limits that exist, so an absent limit cannot be read.
   --  Bounded: every r with Lower <= r <= Upper.
   --  Outside: every r <= Outside_At_Most or r >= Outside_At_Least.
   --  At_Most: every r <= Only_At_Most. At_Least: every r >= Only_At_Least.
   --  Unlimited: every ratio agrees with the data; no limit exists.
   type Ratio_Interval (Kind : Ratio_Kind := Unlimited) is record
      case Kind is
         when Bounded =>
            Lower, Upper : Real := 0.0;

         when Outside =>
            Outside_At_Most, Outside_At_Least : Real := 0.0;

         when At_Most =>
            Only_At_Most : Real := 0.0;

         when At_Least =>
            Only_At_Least : Real := 0.0;

         when Unlimited =>
            null;
      end case;
   end record;
   type Ratio_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Ratio_Interval;

         when False =>
            Error : Ratio_Error := Non_Finite;
      end case;
   end record;
   --  Fieller interval of A / B for plain numbers with standard deviations,
   --  a correlation in -1 .. 1 and a factor K above 0 (K = 1.96 gives about
   --  95 %). Errors: Non_Finite, Negative_Std_Dev, Invalid_Correlation,
   --  Invalid_Factor, Zero_Denominator (B = 0 with U_B = 0).
   function Ratio_Interval_Call
     (A, U_A, B, U_B, Correlation, K : Real) return Ratio_Result;
   --  The same for two uncertain values; the covariance of the shared inputs
   --  gives the correlation. Errors as Ratio_Interval_Call.
   function Ratio_Interval_Of
     (A, B : Uncertain; K : Real) return Ratio_Result;
end Ricemath_Uncertain.Numbers.Ratio;
