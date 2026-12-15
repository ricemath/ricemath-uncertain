with Interfaces;
--  Native floating-point sampling cannot be proved in SPARK.
generic
package Ricemath_Uncertain.Numbers.MC with SPARK_Mode => Off is
   --  Both |sigma_linear-sigma_mc| and |nominal-mean| <= tolerance*sigma_mc.
   --  Values use output units; tolerance is unitless. NaN gives False.
   function Agrees_With (Item : Mc_Result; Linear : Uncertain;
                         Rel_Tol : Real) return Boolean;
   --  Means + Cholesky(cov)*Box_Muller draws; output units follow F.
   --  Sample deviation divides by samples-1; quantiles use nearest rank.
   --  Zero samples or invalid covariance give NaN fields; one gives NaN sigma.
   function Monte_Carlo (Inputs : Value_Vectors.Vector;
                         F : not null access function (X : Real_Array) return Real;
                         Samples : Natural; Seed : Interfaces.Unsigned_64)
                         return Mc_Result;
end Ricemath_Uncertain.Numbers.MC;
