import Foundation
import RiceMathLindblad

let rho: [Double] = [0, 0, 0, 0, 0, 0, 1, 0]
var relaxed = [Double](repeating: 0, count: 8)
try Lindblad.qubitRelaxation(1.0, 0.0, 0.0, rho, 1.0, &relaxed)
print(String(format: "excited population: %.6f", relaxed[6]))
print(String(format: "purity: %.6f", try Lindblad.purityOf(2, relaxed)))
