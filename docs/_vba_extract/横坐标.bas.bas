Attribute VB_Name = "横坐标"
Dim wsHorizontal As Worksheet ' 当前工作表（横坐标）

Sub AddDigitHorizontal(digit As Integer)
    If wsHorizontal Is Nothing Then Set wsHorizontal = ThisWorkbook.Sheets("横坐标") ' 设置当前工作表为横坐标
    
    Dim currentValue As String
    currentValue = wsHorizontal.Range("L11").value
    
    ' 根据L11的长度判断如何处理数字
    Select Case Len(currentValue)
        Case 0
            wsHorizontal.Range("L11").value = digit
        Case 1, 2
            wsHorizontal.Range("L11").value = CLng(currentValue) * 10 + digit
            If Len(wsHorizontal.Range("L11").value) >= 3 Then Call FinalizeNumberHorizontal
    End Select
End Sub

Sub EnterPressedHorizontal()
    If wsHorizontal Is Nothing Then Set wsHorizontal = ThisWorkbook.Sheets("横坐标") ' 设置当前工作表为横坐标
    
    ' 提前结束输入
    If Len(wsHorizontal.Range("L11").value) > 0 Then
        Call FinalizeNumberHorizontal
    End If
End Sub

Sub FinalizeNumberHorizontal()
    On Error GoTo ErrorHandler
    If wsHorizontal Is Nothing Then Set wsHorizontal = ThisWorkbook.Sheets("横坐标") ' 设置当前工作表为横坐标
    
    ' 获取主界面的工作表
    Dim mainSheet As Worksheet
    Set mainSheet = ThisWorkbook.Sheets("主界面")
    
    ' 将L11的值复制到主界面的A13单元格
    mainSheet.Range("A13").value = wsHorizontal.Range("L11").value
    
    ' 清空L11单元格以便下次使用
    wsHorizontal.Range("L11").value = ""
    
    ' 跳转到“纵坐标”工作表
    ThisWorkbook.Sheets("纵坐标").Activate
    
    Exit Sub
ErrorHandler:
    ' 错误处理保持简单，不使用MsgBox提示
End Sub

Sub ButtonBackspace_Horizontal_Click()
    If wsHorizontal Is Nothing Then Set wsHorizontal = ThisWorkbook.Sheets("横坐标") ' 设置当前工作表为横坐标
    
    ' 撤销上一位数字
    Dim currentValue As String
    currentValue = wsHorizontal.Range("L11").value
    
    If Len(currentValue) > 0 Then
        ' 回退一位，并计算新的值
        wsHorizontal.Range("L11").value = Left(currentValue, Len(currentValue) - 1)
        
        ' 如果清空了L11，则重置状态
        If Len(wsHorizontal.Range("L11").value) = 0 Then
            ' 清空后可以认为是初始化状态
        End If
    End If
End Sub

' 下面是为每个数字按钮编写的宏，你可以通过右键点击按钮 -> 指定宏 来关联这些宏
Sub 横坐标0_Click()
    Call AddDigitHorizontal(0)
End Sub

Sub 横坐标1_Click()
    Call AddDigitHorizontal(1)
End Sub

Sub 横坐标2_Click()
    Call AddDigitHorizontal(2)
End Sub

Sub 横坐标3_Click()
    Call AddDigitHorizontal(3)
End Sub

Sub 横坐标4_Click()
    Call AddDigitHorizontal(4)
End Sub

Sub 横坐标5_Click()
    Call AddDigitHorizontal(5)
End Sub

Sub 横坐标6_Click()
    Call AddDigitHorizontal(6)
End Sub

Sub 横坐标7_Click()
    Call AddDigitHorizontal(7)
End Sub

Sub 横坐标8_Click()
    Call AddDigitHorizontal(8)
End Sub

Sub 横坐标9_Click()
    Call AddDigitHorizontal(9)
End Sub

Sub 横坐标Enter_Click()
    Call EnterPressedHorizontal
End Sub

Sub 横坐标Backspace_Click()
    Call ButtonBackspace_Horizontal_Click
End Sub
