Attribute VB_Name = "Sheet2"
Attribute VB_Base = "0{00020820-0000-0000-C000-000000000046}"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = True
Attribute VB_TemplateDerived = False
Attribute VB_Customizable = True
Private Sub Worksheet_SelectionChange(ByVal Target As Range)
    On Error GoTo ErrorHandler ' 启用错误处理
    
    ' 定义触发范围
    Dim triggerRange1 As Range
    Dim triggerRange2 As Range
    
    Set triggerRange1 = Me.Range("A1:A6")
    Set triggerRange2 = Me.Range("B1:B5")
    
    ' 检查是否选择了指定范围内的单元格
    If Not Intersect(Target, Union(triggerRange1, triggerRange2)) Is Nothing And Target.Cells.Count = 1 And Not IsEmpty(Target.value) Then
        ' 将选定单元格的值复制到主界面C13
        ThisWorkbook.Worksheets("主界面").Range("C13").value = Target.value
        
        ' 取消主界面的单元格选择
        ThisWorkbook.Worksheets("主界面").Select
        Application.CutCopyMode = False ' 清除任何剪贴板内容
        ThisWorkbook.Worksheets("主界面").Cells(6, 2).Select ' 取消单元格选择
        
        ' 跳转到横坐标工作表
        Worksheets("横坐标").Activate
    End If

    Exit Sub ' 正常退出，跳过错误处理部分

ErrorHandler:
    Exit Sub ' 发生错误时直接结束运行
End Sub
