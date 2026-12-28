Imports System
Imports System.Globalization
Imports RiceMath.Lindblad

Module Example
    Sub Main()
        Dim rho As Double() = {0, 0, 0, 0, 0, 0, 1, 0}
        Dim relaxed(7) As Double
        LindbladMath.QubitRelaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed)
        Console.WriteLine("excited population: " & relaxed(6).ToString("F6", CultureInfo.InvariantCulture))
        Console.WriteLine("purity: " & LindbladMath.PurityOf(2, relaxed).ToString("F6", CultureInfo.InvariantCulture))
        Try
            LindbladMath.Destroy(17, New Double(599) {})
        Catch failure As LindbladException
            Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field & ": " & failure.Reason)
        End Try
    End Sub
End Module
