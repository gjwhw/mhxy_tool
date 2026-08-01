Attribute VB_Name = "主功能区"
Sub CopyChartToMain(sourceSheetName As String)
    Dim ws As Worksheet
    Dim chartObj As ChartObject
    Dim hasCharts As Boolean
    Dim chartIndex As Integer
    Dim valueToCheck As Long
    Dim targetCell As String
    Set ws = ThisWorkbook.Sheets("主界面")
    
    ' 删除主界面中已有的图表
    hasCharts = (ws.ChartObjects.Count > 0)
    If hasCharts Then
        For Each chartObj In ws.ChartObjects
            chartObj.Delete
        Next chartObj
    End If
    
    ' 特殊处理 "大唐境外"
    If sourceSheetName = "大唐境外" Then
        valueToCheck = ws.Range("A13").value
        
        If valueToCheck < 250 Then
            chartIndex = 1
        ElseIf valueToCheck >= 250 And valueToCheck <= 400 Then
            chartIndex = 2
        Else
            chartIndex = 3
        End If
        
        ' 选择并复制指定工作表中的第 chartIndex 个图表
        With ThisWorkbook.Sheets(sourceSheetName)
            .ChartObjects(chartIndex).Activate
            .ChartObjects(chartIndex).Chart.ChartArea.Copy
        End With
    Else
        ' 选择并复制指定工作表中的第一个图表
        With ThisWorkbook.Sheets(sourceSheetName)
            .ChartObjects(1).Activate
            .ChartObjects(1).Chart.ChartArea.Copy
        End With
    End If
    
    ' 返回主界面并粘贴图表
    ws.Select
    ws.Range("C1").Select
    ws.Paste
    On Error GoTo 0
End Sub

Sub 建邺城()
    Call CopyChartToMain("建邺城")
End Sub

Sub 江南野外()
    Call CopyChartToMain("江南野外")
End Sub

Sub 女儿村()
    Call CopyChartToMain("女儿村")
End Sub

Sub 长寿村()
    Call CopyChartToMain("长寿村")
End Sub

Sub 傲来国()
    Call CopyChartToMain("傲来国")
End Sub

Sub 朱紫国()
    Call CopyChartToMain("朱紫国")
End Sub

Sub 西梁女国()
    Call CopyChartToMain("西梁女国")
End Sub

Sub 宝象国()
    Call CopyChartToMain("宝象国")
End Sub

Sub 普陀山()
    Call CopyChartToMain("普陀山")
End Sub

Sub 五庄观()
    Call CopyChartToMain("五庄观")
End Sub

Sub 大唐境外()
    Call CopyChartToMain("大唐境外")
End Sub
