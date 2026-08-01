Attribute VB_Name = "纵坐标"
Dim wsVertical As Worksheet ' 当前工作表（纵坐标）

Sub AddDigitVertical(digit As Integer)
    If wsVertical Is Nothing Then Set wsVertical = ThisWorkbook.Sheets("纵坐标") ' 设置当前工作表为纵坐标
    
    Dim currentValue As String
    currentValue = wsVertical.Range("L11").value
    
    ' 根据L11的长度判断如何处理数字
    Select Case Len(currentValue)
        Case 0
            wsVertical.Range("L11").value = digit
        Case 1, 2
            wsVertical.Range("L11").value = CLng(currentValue) * 10 + digit
            If Len(wsVertical.Range("L11").value) >= 3 Then Call FinalizeNumberVertical
    End Select
End Sub

Sub EnterPressedVertical()
    If wsVertical Is Nothing Then Set wsVertical = ThisWorkbook.Sheets("纵坐标") ' 设置当前工作表为纵坐标
    
    ' 提前结束输入
    If Len(wsVertical.Range("L11").value) > 0 Then
        Call FinalizeNumberVertical
    End If
End Sub

Sub FinalizeNumberVertical()
    On Error GoTo ErrorHandler
    If wsVertical Is Nothing Then Set wsVertical = ThisWorkbook.Sheets("纵坐标") ' 设置当前工作表为纵坐标
    
    ' 获取主界面的工作表
    Dim mainSheet As Worksheet
    Set mainSheet = ThisWorkbook.Sheets("主界面")
    
    ' 将L11的值复制到主界面的B13单元格
    mainSheet.Range("B13").value = wsVertical.Range("L11").value
    
    ' 清空L11单元格以便下次使用
    wsVertical.Range("L11").value = ""
    
    ' 跳转到“主界面”工作表
    mainSheet.Activate
    
    ' 运行名称等于C13单元格文本的宏
    Dim macroName As String
    macroName = mainSheet.Range("C13").value
    Application.Run macroName
    
    Exit Sub
ErrorHandler:
    ' 错误处理保持简单，不使用MsgBox提示
End Sub

Sub ButtonBackspace_Vertical_Click()
    If wsVertical Is Nothing Then Set wsVertical = ThisWorkbook.Sheets("纵坐标") ' 设置当前工作表为纵坐标
    
    ' 撤销上一位数字
    Dim currentValue As String
    currentValue = wsVertical.Range("L11").value
    
    If Len(currentValue) > 0 Then
        ' 回退一位，并计算新的值
        wsVertical.Range("L11").value = Left(currentValue, Len(currentValue) - 1)
        
        ' 如果清空了L11，则重置状态
        If Len(wsVertical.Range("L11").value) = 0 Then
            ' 清空后可以认为是初始化状态
        End If
    End If
End Sub

' 下面是为每个数字按钮编写的宏，你可以通过右键点击按钮 -> 指定宏 来关联这些宏
Sub 纵坐标0_Click()
    Call AddDigitVertical(0)
End Sub

Sub 纵坐标1_Click()
    Call AddDigitVertical(1)
End Sub

Sub 纵坐标2_Click()
    Call AddDigitVertical(2)
End Sub

Sub 纵坐标3_Click()
    Call AddDigitVertical(3)
End Sub

Sub 纵坐标4_Click()
    Call AddDigitVertical(4)
End Sub

Sub 纵坐标5_Click()
    Call AddDigitVertical(5)
End Sub

Sub 纵坐标6_Click()
    Call AddDigitVertical(6)
End Sub

Sub 纵坐标7_Click()
    Call AddDigitVertical(7)
End Sub

Sub 纵坐标8_Click()
    Call AddDigitVertical(8)
End Sub

Sub 纵坐标9_Click()
    Call AddDigitVertical(9)
End Sub

Sub 纵坐标Enter_Click()
    Call EnterPressedVertical
End Sub

Sub 纵坐标Backspace_Click()
    Call ButtonBackspace_Vertical_Click
End Sub
