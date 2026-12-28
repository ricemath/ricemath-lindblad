Imports System
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Lindblad

' Calls the assembly from Visual Basic, one function of each form, and compares
' the results with the rows that the C# tests replay (same bits, same bound).
Module Program
    Private Rows As New Dictionary(Of String, String())

    Private Function Bits(encoded As String) As Double()
        If encoded = "-" Then Return New Double() {}
        Return encoded.Split(";"c).Select(Function(w) BitConverter.Int64BitsToDouble(CLng(ULong.Parse(w, NumberStyles.HexNumber, CultureInfo.InvariantCulture)))).ToArray()
    End Function

    Private Sub Require(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Row(id As String) As String()
        Require(Rows.ContainsKey(id), "no replay row " & id)
        Return Rows(id)
    End Function

    Private Sub SameBits(actual As IEnumerable(Of Double), expected As Double(), id As String)
        Dim a As Double() = actual.ToArray()
        Require(a.Length = expected.Length, id & " length " & a.Length.ToString(CultureInfo.InvariantCulture))
        For i As Integer = 0 To a.Length - 1
            Require(BitConverter.DoubleToInt64Bits(a(i)) = BitConverter.DoubleToInt64Bits(expected(i)), id & " bits differ at " & i.ToString(CultureInfo.InvariantCulture))
        Next
    End Sub

    Private Sub NumbersOnly()
        Dim id As String = "values:298:driven_qubit_steady_state:generic"
        Dim r As String() = Row(id)
        Dim x As Double() = Bits(r(4))
        Dim output(7) As Double
        LindbladMath.DrivenQubitSteadyState(x(0), x(1), x(2), x(3), output)
        SameBits(output, Bits(r(5)), id)
    End Sub

    Private Sub SinglePrecision()
        Dim id As String = "values_f32:285:qubit_relaxation:generic"
        Dim r As String() = Row(id)
        Dim x As Double() = Bits(r(4))
        Dim rho As Single() = x.Skip(4).Take(8).Select(Function(v) CSng(v)).ToArray()
        Dim output(7) As Single
        LindbladMath.QubitRelaxation(CSng(x(0)), CSng(x(1)), CSng(x(2)), rho, CSng(x(12)), output)
        SameBits(output.Select(Function(v) CDbl(v)), Bits(r(5)), id)
    End Sub

    Private Sub ArrayForm()
        Dim id As String = "values:61:destroy:exact"
        Dim r As String() = Row(id)
        Dim d As Integer = CInt(Bits(r(4))(0))
        Dim output(2 * d * d - 1) As Double
        LindbladMath.Destroy(d, output)
        SameBits(output, Bits(r(5)), id)
    End Sub

    Private Sub RecordForm()
        Dim id As String = "values:113:coherent_ket:generic"
        Dim r As String() = Row(id)
        Dim x As Double() = Bits(r(4))
        Dim d As Integer = CInt(x(0))
        Dim output(2 * d - 1) As Double
        LindbladMath.CoherentKet(d, New Complex(x(1), x(2)), output)
        SameBits(output, Bits(r(5)), id)
    End Sub

    Private Sub Rejected()
        Dim id As String = "values:64:destroy:error"
        Dim r As String() = Row(id)
        Dim caught As LindbladException = Nothing
        Try
            LindbladMath.Destroy(17, New Double(599) {})
        Catch failure As LindbladException
            caught = failure
        End Try
        Require(caught IsNot Nothing, "no exception")
        Require(caught.Kind = LindbladErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Require(caught.Field = "d" AndAlso caught.Field = r(7), "field " & caught.Field)
        Require(caught.Code = Integer.Parse(r(6), CultureInfo.InvariantCulture), "code " & caught.Code.ToString(CultureInfo.InvariantCulture))
    End Sub

    Private Sub PageNames()
        Dim text As String = File.ReadAllText("vb/README.md")
        Dim names As New HashSet(Of String)(GetType(LindbladMath).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim seen As Integer = 0
        For Each m As Match In Regex.Matches(text, "^\| `(\w+)\(", RegexOptions.Multiline)
            Require(names.Contains(m.Groups(1).Value), "page names a function that is not in the assembly: " & m.Groups(1).Value)
            seen += 1
        Next
        Require(seen >= 40, "function table too short: " & seen.ToString(CultureInfo.InvariantCulture))
        Dim expected As String = "excited population: 0.367879" & vbLf & "purity: 0.534912" & vbLf
        Require(text.Contains(expected), "page output differs")
    End Sub

    Function Main(args As String()) As Integer
        Dim watch As Stopwatch = Stopwatch.StartNew()
        Try
            For Each line As String In File.ReadAllLines(args(0))
                Dim cells As String() = line.Split(ControlChars.Tab(0))
                If cells.Length > 7 AndAlso cells(0) = "R" Then Rows(cells(3)) = cells
            Next
            Dim result As Integer = LindbladMath.RunOnLargeStack(Function()
                                                                     NumbersOnly()
                                                                     SinglePrecision()
                                                                     ArrayForm()
                                                                     RecordForm()
                                                                     Rejected()
                                                                     PageNames()
                                                                     Return 0
                                                                 End Function)
            Require(watch.Elapsed.TotalSeconds < 60, "tests exceed one minute")
            Console.WriteLine("Visual Basic tests passed (" & watch.Elapsed.TotalSeconds.ToString("F3", CultureInfo.InvariantCulture) & " s)")
            Return result
        Catch failure As Exception
            Console.Error.WriteLine("Visual Basic tests FAILED: " & failure.ToString())
            Return 1
        End Try
    End Function
End Module
