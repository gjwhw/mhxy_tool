Attribute VB_Name = "快捷键区"
Sub JumpToScenario()
Attribute JumpToScenario.VB_ProcData.VB_Invoke_Func = "q\n14"
    ' 直接跳转到"主界面"工作表，无需检查当前工作表
    Worksheets("主界面").Activate
End Sub

Sub JumpToScenario2()
Attribute JumpToScenario2.VB_ProcData.VB_Invoke_Func = "Q\n14"
    ' 直接跳转到"横坐标"工作表，无需检查当前工作表
    Worksheets("横坐标").Activate
End Sub
