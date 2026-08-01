Attribute VB_Name = "Sheet15"
Attribute VB_Base = "0{00020820-0000-0000-C000-000000000046}"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = True
Attribute VB_TemplateDerived = False
Attribute VB_Customizable = True
Private Sub Worksheet_SelectionChange(ByVal Target As Range)
    On Error GoTo ErrorHandler ' 启用错误处理
    
    ' 定义起始数字的映射
    Dim startNumbers As Object
    Set startNumbers = CreateObject("Scripting.Dictionary")
    
    ' 添加每个单元格对应的起始数字
    startNumbers.Add "$A$1", 0   '
    startNumbers.Add "$B$1", 100  '
    startNumbers.Add "$C$1", 200  '
    startNumbers.Add "$D$1", 300  '
    startNumbers.Add "$E$1", 400  '
    startNumbers.Add "$F$1", 500
    startNumbers.Add "$G$1", 600  '

    ' 检查是否点击了指定的第一行单元格
    If Not Intersect(Target, Me.Range("A1:G1")) Is Nothing And startNumbers.Exists(Target.Address) Then
        Dim startNum As Long
        startNum = startNumbers(Target.Address)
        
        ' 清除之前的数据
        Me.Range("A2:J11").ClearContents
        
        ' 填充数据
        Dim i As Integer, j As Integer, counter As Integer
        counter = startNum
        For i = 2 To 11 ' 行数
            For j = 1 To 10 ' 列数
                Cells(i, j).value = counter
                counter = counter + 1
                If counter > startNum + 99 Then Exit For ' 确保不超过100个数字
            Next j
            If counter > startNum + 99 Then Exit For ' 确保不超过100个数字
        Next i
    ElseIf Target.Row > 1 And Target.Cells.Count = 1 And Not IsEmpty(Target.value) Then
        ' 如果点击的是除第一行外的任意非空单元格，则复制该单元格的内容到主界面A13
        ThisWorkbook.Worksheets("主界面").Range("A13").value = Target.value
        
        ' 取消横坐标工作表的单元格选择
        Me.Cells(1, 1).Select ' 选择A1单元格以取消任何单元格的选择
        
        ' 跳转到名为"纵坐标"的工作表
        Worksheets("纵坐标").Activate
    End If

    Exit Sub ' 正常退出，跳过错误处理部分

ErrorHandler:
    Exit Sub ' 发生错误时直接结束运行
End Sub
