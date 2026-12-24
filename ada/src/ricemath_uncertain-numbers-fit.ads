--  Native floating-point arithmetic cannot be proved in SPARK.

generic
package Ricemath_Uncertain.Numbers.Fit with SPARK_Mode => Off is
   type Fit_Error is
     (Too_Few_Points,
      Dimension_Mismatch,
      Non_Finite,
      Invalid_Uncertainty,
      Singular,
      Not_Positive_Definite,
      No_Degrees_Of_Freedom,
      No_Convergence);
   --  Matrices are flat, row-major arrays; Cov_Len is P * P.
   --  Params (1 .. P) and Cov (1 .. P * P) are in model units; Chi2 has
   --  no unit. Failure carries the error kind.
   type Fit_Result
     (Success : Boolean;
      P       : Natural;
      Cov_Len : Natural)
   is record
      case Success is
         when True =>
            Params : Real_Array (1 .. P) := [others => 0.0];
            Cov    : Real_Array (1 .. Cov_Len) := [others => 0.0];
            Chi2   : Real := 0.0;
            Dof    : Natural := 0;
            Scale  : Real := 1.0;

         when False =>
            Error : Fit_Error := Singular;
      end case;
   end record;
   --  y = a + b*x, weights 1/sy**2; Params = (a, b), Cov is 2 by 2.
   --  Scale_By_Reduced_Chi2 multiplies Cov by chi2/dof.
   function Fit_Line_Weighted
     (X, Y, Sy : Real_Array; Scale_By_Reduced_Chi2 : Boolean := False)
      return Fit_Result;
   --  Line with standard deviations in x and y; Rho is the correlation
   --  of the errors per point (empty array means zero).
   function Fit_Line_York
     (X, Y, Sx, Sy, Rho     : Real_Array;
      Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result;
   --  Polynomial of the given degree; Params run from the constant term.
   function Fit_Polynomial
     (X, Y, Sy              : Real_Array;
      Degree                : Natural;
      Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result;
   --  Design is row-major, Y'Length rows by P columns.
   function Fit_Linear_Model
     (Design                : Real_Array;
      P                     : Positive;
      Y, Sy                 : Real_Array;
      Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result;
   --  Generalised least squares; Cov_Y is row-major n by n.
   function Fit_Gls
     (Design                : Real_Array;
      P                     : Positive;
      Y, Cov_Y              : Real_Array;
      Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result;
   --  Value and standard deviation of a + b*x for a fitted line.
   type Prediction is record
      Value, Std_Dev : Real;
   end record;
   function Line_Predict
     (Params, Cov : Real_Array; X : Real) return Prediction;
   --  Correlated values from fit results (Params, row-major Cov).
   function Fit_Parameters (Params, Cov : Real_Array) return Values_Result;
end Ricemath_Uncertain.Numbers.Fit;
