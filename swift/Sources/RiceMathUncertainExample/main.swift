import Foundation
import RiceMathUncertain

let length = try Uncertain.newInput(4.00, 0.02)
let width = try Uncertain.newInput(3.00, 0.01)
let area = try length.mul(width)
let nominal = try area.nominal()
let stdDev = try area.stdDev()
print(String(format: "%.2f +/- %.3f", nominal, stdDev))
