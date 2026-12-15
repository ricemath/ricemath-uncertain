with AUnit.Assertions;
with Ricemath_Uncertain.Numbers;
with Ricemath_Uncertain.Numbers.MC;
--  Native floating-point validation cannot be proved in SPARK.

package body Edge_Checks
  with SPARK_Mode => Off
is
   package N is new Ricemath_Uncertain.Numbers (Real);
   package MC is new N.MC;
   use AUnit.Assertions;
   use Ricemath_Uncertain;
   use N;
   procedure Matrix_Boundaries;
   procedure Matrix_Boundaries is
      T       : constant Real :=
        Real'Max (Scalar.Of_64 (1.0E-12), 64.0 * Real'Model_Epsilon);
      Outside : constant Real := Real'Adjacent (T, Real'Last);
      procedure Check (Cov : Matrix; Expected : Error_Kind);
      procedure Check (Cov : Matrix; Expected : Error_Kind) is
         R : constant Values_Result := Correlated_Values ([0.0, 0.0], Cov);
      begin
         Assert (not R.Success and then R.Kind = Expected, "boundary error");
      end Check;
   begin
      --  Given unit scale, when residual equals tolerance, then it is valid.
      Assert
        (Correlated_Values ([0.0, 0.0], [[1.0, 0.0], [0.0, -T]]).Success,
         "negative pivot at tolerance");
      Assert
        (Correlated_Values ([0.0, 0.0], [[0.0, T], [T, 1.0]]).Success,
         "zero pivot at tolerance");
      Assert
        (Correlated_Values ([0.0, 0.0], [[0.0, 0.0], [T, 1.0]]).Success,
         "symmetry at tolerance");
      --  Given the next real outside tolerance, when checked, then reject.
      Check ([[1.0, 0.0], [0.0, -Outside]], Not_Positive_Semidefinite);
      Check ([[0.0, Outside], [Outside, 1.0]], Not_Positive_Semidefinite);
      Check ([[0.0, 0.0], [Outside, 1.0]], Not_Symmetric);
      Check ([[Scalar.Infinity, 0.0], [1.0, -1.0]], Non_Finite_Covariance);
      Check ([[Scalar.NaN]], Dimension_Mismatch);
   end Matrix_Boundaries;
   procedure Sparse_Covariance;
   procedure Sparse_Covariance is
      A : constant Uncertain := New_Input (0.0, 2.0).Value;
      B : constant Uncertain := New_Input (0.0, 3.0).Value;
      C : constant Uncertain := New_Input (0.0, 4.0).Value;
   begin
      --  Given overlapping sparse inputs, when merged, then only B is shared.
      Assert (Covariance (A + B, B + C) = 9.0, "forward sparse merge");
      Assert (Covariance (B + C, A + B) = 9.0, "reverse sparse merge");
      Assert (Covariance (A + B, A + B) = 13.0, "self covariance");
   end Sparse_Covariance;
   procedure Agreement_Boundaries;
   procedure Agreement_Boundaries is
      R : constant Mc_Result := (2, 0.0, 4.0, 0.0, 0.0);
   begin
      --  Given exact differences at the boundary, when compared,
      --  then the agreement check is inclusive.
      for Sigma of Real_Array'[3.0, 5.0] loop
         Assert
           (MC.Agrees_With (R, New_Input (0.0, Sigma).Value, 0.25),
            "inclusive sigma boundary");
         Assert
           (not MC.Agrees_With (R, New_Input (0.0, Sigma).Value, 0.125),
            "outside sigma boundary");
      end loop;
      Assert
        (MC.Agrees_With (R, New_Input (1.0, 4.0).Value, 0.25),
         "inclusive mean boundary");
      Assert
        (not MC.Agrees_With (R, New_Input (2.0, 4.0).Value, 0.25),
         "outside mean boundary");
      Assert
        (MC.Agrees_With (R, New_Input (0.0, 4.0).Value, 0.0),
         "zero tolerance");
      Assert
        (not MC.Agrees_With (R, New_Input (0.0, 4.0).Value, Scalar.NaN),
         "NaN tolerance");
   end Agreement_Boundaries;
   procedure Quantile_Ranks;
   procedure Quantile_Ranks is
      Calls : Natural := 0;
      function Descending (X : Real_Array) return Real;
      function Descending (X : Real_Array) return Real is
         pragma Unreferenced (X);
      begin
         Calls := Calls + 1;
         return Real (81 - Calls);
      end Descending;
      Empty : constant Value_Vectors.Vector := Value_Vectors.Empty_Vector;
      R     : constant Mc_Result :=
        MC.Monte_Carlo (Empty, Descending'Access, 80, 1);
   begin
      --  Given 80 descending values, when sorted, then ranks are 2 and 78.
      Assert (Calls = 80 and then R.Samples = 80, "callback count");
      Assert (R.Mean = 40.5, "sample mean");
      Assert (R.Low = 2.0 and then R.High = 78.0, "integer quantile ranks");
   end Quantile_Ranks;
   procedure Extreme_Correlation;
   procedure Extreme_Correlation is
      Small : constant Real :=
        (if Real'Digits < 10
         then Real (Long_Float'(1.0E-30))
         else Real (Long_Float'(1.0E-200)));
      Large : constant Real := 1.0 / Small;
   begin
      --  Given extreme sigma, when normalized, then correlation stays finite.
      for Sigma of Real_Array'[Small, Large] loop
         declare
            X : constant Uncertain := New_Input (1.0, Sigma).Value;
         begin
            Assert (Std_Dev (X) = Sigma, "scaled norm");
            Assert (Correlation (X, X) = 1.0, "self correlation");
            Assert (Correlation (X, -X) = -1.0, "scaled anticorrelation");
         end;
      end loop;
   end Extreme_Correlation;
   procedure Undefined_Norm;
   procedure Undefined_Norm is
      Infinite    : constant Uncertain :=
        New_Input (1.0, Scalar.Infinity).Value;
      Undefined   : constant Uncertain := Sqrt (New_Input (0.0, 1.0).Value);
      Independent : constant Uncertain := New_Input (2.0, 1.0).Value;
   begin
      --  Given NaN and infinite terms, when folded, then NaN wins both ways.
      Assert (Scalar.Is_NaN (Std_Dev (Infinite + Undefined)), "NaN last");
      Assert (Scalar.Is_NaN (Std_Dev (Undefined + Infinite)), "NaN first");
      Assert (Covariance (Undefined, Independent) = 0.0, "disjoint NaN");
      Assert (Covariance (Independent, Undefined) = 0.0, "reverse NaN");
   end Undefined_Norm;
   procedure Run is
   begin
      Matrix_Boundaries;
      Sparse_Covariance;
      Agreement_Boundaries;
      Quantile_Ranks;
      Extreme_Correlation;
      Undefined_Norm;
   end Run;
end Edge_Checks;
