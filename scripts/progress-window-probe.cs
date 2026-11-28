using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class ConverterProgressProbe {
    public delegate bool EnumProc(IntPtr window,IntPtr value);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback,IntPtr value);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr window,EnumProc callback,IntPtr value);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window,out uint process);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr window,StringBuilder text,int count);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr window,StringBuilder text,int count);
    [DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr window);
    [DllImport("user32.dll")] static extern IntPtr GetWindowLongPtrW(IntPtr window,int index);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window,out Rect rect);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr window);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window,IntPtr dc,uint flags);
    [DllImport("user32.dll")] static extern IntPtr SendMessageW(IntPtr window,uint message,IntPtr wparam,IntPtr lparam);
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr window,uint message,IntPtr wparam,IntPtr lparam);
    [StructLayout(LayoutKind.Sequential)] public struct Rect {public int Left,Top,Right,Bottom;}
    public sealed class Control {public long Handle;public int Id;public string ClassName,Text;public bool Visible;}
    public static string Text(IntPtr window) {var text=new StringBuilder(4096);GetWindowText(window,text,text.Capacity);return text.ToString();}
    public static string ClassName(IntPtr window) {var text=new StringBuilder(256);GetClassName(window,text,text.Capacity);return text.ToString();}
    public static Control[] Controls(IntPtr window) {
        var result=new List<Control>();
        EnumChildWindows(window,(child,value)=>{result.Add(new Control{Handle=child.ToInt64(),Id=GetDlgCtrlID(child),ClassName=ClassName(child),Text=Text(child),Visible=IsWindowVisible(child)});return true;},IntPtr.Zero);
        return result.ToArray();
    }
    public static IntPtr Find(int process) {
        IntPtr found=IntPtr.Zero;
        EnumWindows((window,value)=>{
            uint owner;GetWindowThreadProcessId(window,out owner);
            if(owner==process&&IsWindowVisible(window)&&Text(window)=="MediaConvertor") {
                foreach(var child in Controls(window))if(child.ClassName=="msctls_progress32"){found=window;return false;}
            }
            return true;
        },IntPtr.Zero);
        return found;
    }
    public static string[] Describe(int process) {
        var result=new List<string>();
        EnumWindows((window,value)=>{
            uint owner;GetWindowThreadProcessId(window,out owner);
            if(owner==process&&IsWindowVisible(window)) {
                result.Add(ClassName(window)+": "+Text(window));
                foreach(var child in Controls(window))result.Add("  "+child.ClassName+" #"+child.Id+": "+child.Text);
            }
            return true;
        },IntPtr.Zero);
        return result.ToArray();
    }
    public static bool Marquee(IntPtr window) {
        foreach(var child in Controls(window))if(child.ClassName=="msctls_progress32")return (GetWindowLongPtrW((IntPtr)child.Handle,-16).ToInt64()&8)!=0;
        return false;
    }
    public static void Cancel(IntPtr window) {
        foreach(var child in Controls(window))if(child.ClassName=="Button"&&child.Visible) {SendMessageW((IntPtr)child.Handle,0xf5,IntPtr.Zero,IntPtr.Zero);return;}
        throw new Exception("No Cancel button in the progress dialog");
    }
    public static void Close(IntPtr window) {if(!PostMessageW(window,0x10,IntPtr.Zero,IntPtr.Zero))throw new Exception("Cannot close progress dialog");}
}
