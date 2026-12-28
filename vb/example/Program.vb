Imports RiceMath.Uncertain

Module Room
    Sub Main()
        Using length = Uncertain.NewInput(4.0, 0.02)
            Using width = Uncertain.NewInput(3.0, 0.01)
                Using area = length.Mul(width)
                    Console.WriteLine("{0:F2} +/- {1:F3}", area.Nominal(), area.StdDev())
                End Using
            End Using
        End Using
    End Sub
End Module
