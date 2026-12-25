--  Native floating-point arithmetic cannot be proved in SPARK.

generic
package Ricemath_Uncertain.Numbers.Combine with SPARK_Mode => Off is
   type Combine_Error is
     (Empty,
      Dimension_Mismatch,
      Non_Finite,
      Invalid_Uncertainty,
      Not_Positive_Definite);
   --  Values and Mean have the unit of the inputs; Chi2 and Birge_Ratio have
   --  no unit. Dof is n - 1.
   type Combine_Stats is record
      Mean        : Real := 0.0;
      U_Internal  : Real := 0.0;
      Chi2        : Real := 0.0;
      Dof         : Natural := 0;
      Birge_Ratio : Real := 1.0;
      U_External  : Real := 0.0;
   end record;
   type Combine_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Stats : Combine_Stats;

         when False =>
            Error : Combine_Error := Empty;
      end case;
   end record;
   --  Weights 1/u**2; U_External = U_Internal * Birge_Ratio.
   --  Errors: Empty, Dimension_Mismatch, Non_Finite (a value),
   --  Invalid_Uncertainty (u not finite or not above 0).
   function Weighted_Mean (Values, U : Real_Array) return Combine_Result;
   --  As Weighted_Mean with U_External = U_Internal * max (1, Birge_Ratio).
   function Weighted_Mean_Scaled
     (Values, U : Real_Array) return Combine_Result;
   --  Cov is the flat, row-major n by n covariance matrix, in squared units.
   --  Errors as Weighted_Mean, and Not_Positive_Definite.
   function Weighted_Mean_Correlated
     (Values, Cov : Real_Array) return Combine_Result;
   type Weights_Result
     (Success : Boolean;
      Count   : Natural)
   is record
      case Success is
         when True =>
            Weights : Real_Array (1 .. Count);

         when False =>
            Error : Combine_Error := Empty;
      end case;
   end record;
   --  The weights w_i / sum w of the plain mean; they add up to 1.
   function Weights_Of_Mean (U : Real_Array) return Weights_Result;
   type Agree_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Agrees : Boolean := False;

         when False =>
            Error : Combine_Error := Empty;
      end case;
   end record;
   --  |A - B| <= K * sqrt (U_A**2 + U_B**2 - 2 * R * U_A * U_B).
   --  Errors: Non_Finite for a value; Invalid_Uncertainty for u <= 0, R
   --  outside -1 .. 1 or K < 0.
   function Agrees_Within
     (A, U_A, B, U_B, Correlation, K : Real) return Agree_Result;
   type Mean_Of_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Mean  : Value_Vectors.Vector;  --  one element: the mean
            Stats : Combine_Stats;

         when False =>
            Error : Combine_Error := Empty;
      end case;
   end record;
   --  Weighted mean of values that share sources of uncertainty. The mean
   --  is a linear sum of the inputs, so it goes on in a propagation.
   --  Errors as Weighted_Mean_Correlated; fully correlated or exact inputs
   --  give Not_Positive_Definite.
   function Weighted_Mean_Of
     (Values : Value_Vectors.Vector) return Mean_Of_Result;
end Ricemath_Uncertain.Numbers.Combine;
