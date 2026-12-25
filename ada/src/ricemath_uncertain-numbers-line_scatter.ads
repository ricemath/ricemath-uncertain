with Interfaces;
with Ricemath_Uncertain.Numbers.Fit;
--  Native floating-point arithmetic cannot be proved in SPARK.

generic
package Ricemath_Uncertain.Numbers.Line_Scatter with SPARK_Mode => Off is
   package F is new Fit;
   subtype Fit_Error is F.Fit_Error;
   --  The Rust enum line_scatter::BcesLine, in the same order.
   type Bces_Line is (Y_On_X, X_On_Y, Bisector, Orthogonal);
   type Bool_Array is array (Natural range <>) of Boolean;

   --  The Rust results with several values. Params = (a, b) and Cov is the
   --  row-major 2 by 2 matrix, both in model units. Fields that a function
   --  does not fill are zero.
   --  Bces: Mean_X, Mean_Y, Intrinsic_Variance (y units squared).
   --  Scatter and At_Chi2: Intrinsic_Sd (y units), Chi2, Dof.
   --  Ml: Intrinsic_Sd, Intrinsic_Variance, Variance_Sd (only when
   --  Has_Variance_Sd), Ln_Likelihood.
   type Line_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Params              : Real_Array (1 .. 2) := [others => 0.0];
            Cov                 : Real_Array (1 .. 4) := [others => 0.0];
            Mean_X, Mean_Y      : Real := 0.0;
            Intrinsic_Sd        : Real := 0.0;
            Intrinsic_Variance  : Real := 0.0;
            Variance_Sd         : Real := 0.0;
            Has_Variance_Sd     : Boolean := False;
            Chi2, Ln_Likelihood : Real := 0.0;
            Dof                 : Natural := 0;

         when False =>
            Error : Fit_Error := F.Singular;
      end case;
   end record;

   type Real_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real := 0.0;

         when False =>
            Error : Fit_Error := F.Singular;
      end case;
   end record;

   --  Rho may be empty (no correlation). Sx may hold zeros; Sy must be
   --  finite and not negative for BCES, and positive for the other functions.
   --  BCES line fit with errors in both variables (Akritas & Bershady 1996).
   function Fit_Line_Bces
     (X, Y, Sx, Sy, Rho : Real_Array; Line : Bces_Line) return Line_Result;
   --  Chi squared of the line Params = (a, b) with scatter Intrinsic_Sd.
   function Line_Chi2
     (X, Y, Sx, Sy, Rho, Params : Real_Array; Intrinsic_Sd : Real)
      return Real_Result;
   --  Natural log of the likelihood of the same model.
   function Line_Ln_Likelihood
     (X, Y, Sx, Sy, Rho, Params : Real_Array; Intrinsic_Sd : Real)
      return Real_Result;
   --  Scatter for a reduced chi squared of 1 (Tremaine et al. 2002).
   function Fit_Line_Scatter (X, Y, Sx, Sy, Rho : Real_Array)
      return Line_Result;
   --  Smallest scatter whose York fit has chi squared not above Target.
   function Line_Scatter_At_Chi2
     (X, Y, Sx, Sy, Rho : Real_Array; Target_Chi2 : Real) return Line_Result;
   --  Maximum-likelihood line with scatter; needs 4 points.
   function Fit_Line_Scatter_Ml (X, Y, Sx, Sy, Rho : Real_Array)
      return Line_Result;

   --  Bayesian line fit with upper limits (Kelly 2007), Gibbs sampler.
   --  Rho and Upper_Limit may be empty; Y is the limit where a flag is set.
   type Bayes_Options is record
      Components : Integer := 3;
      Burn_In    : Integer := 5000;
      Samples    : Integer := 20000;
      Thin       : Integer := 1;
      Seed       : Interfaces.Unsigned_64 := 0;
   end record;
   --  Params = posterior means (alpha, beta); Cov their covariance.
   --  Chain holds alpha, beta, sigma**2 for each kept sweep.
   type Bayes_Result (Success : Boolean := False; Chain_Len : Natural := 0)
   is record
      case Success is
         when True =>
            Params       : Real_Array (1 .. 2) := [others => 0.0];
            Cov          : Real_Array (1 .. 4) := [others => 0.0];
            Scatter_Mean : Real := 0.0;
            Scatter_Sd   : Real := 0.0;
            Samples      : Natural := 0;
            Chain        : Real_Array (1 .. Chain_Len) := [others => 0.0];

         when False =>
            Error : Fit_Error := F.Singular;
      end case;
   end record;
   --  4 n + 7 components, the length of the Rust work buffer.
   function Line_Bayes_Work_Len (N, Components : Natural) return Natural
   is (4 * N + 7 * Components);
   function Fit_Line_Bayes
     (X, Y, Sx, Sy, Rho : Real_Array;
      Upper_Limit       : Bool_Array;
      Options           : Bayes_Options := (others => <>)) return Bayes_Result;
end Ricemath_Uncertain.Numbers.Line_Scatter;
