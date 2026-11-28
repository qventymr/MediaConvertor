using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class MediaConvertorShellProbe {
    public static string IconPreviewPath;
    public sealed class IconInfo { public int Width,Height,Stride,BitsPerPixel,VisiblePixels; }
    public static IconInfo LastIcon;
    public static byte[] IconPixels;
    [StructLayout(LayoutKind.Sequential)]
    struct MenuInfo {public uint Size,Mask,Type,State,ID;public IntPtr Submenu,Checked,Unchecked;public UIntPtr Data;public IntPtr Text;public uint Characters;public IntPtr Bitmap;}
    [StructLayout(LayoutKind.Sequential)]
    struct NativeBitmap {public int Type,Width,Height,Stride;public ushort Planes,BitsPerPixel;public IntPtr Bits;}
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern bool GetMenuItemInfo(IntPtr menu,uint position,bool byPosition,ref MenuInfo info);
    [DllImport("gdi32.dll",CharSet=CharSet.Unicode)]static extern int GetObject(IntPtr handle,int size,out NativeBitmap bitmap);
    static void CaptureIcon(IntPtr menu,int index) {
        if(String.IsNullOrEmpty(IconPreviewPath))return;
        var item=new MenuInfo{Size=(uint)Marshal.SizeOf(typeof(MenuInfo)),Mask=0x80};
        if(!GetMenuItemInfo(menu,(uint)index,true,ref item)||item.Bitmap==IntPtr.Zero)throw new Exception("MediaConvertor menu item has no icon bitmap");
        NativeBitmap bitmap;
        if(GetObject(item.Bitmap,Marshal.SizeOf(typeof(NativeBitmap)),out bitmap)==0||bitmap.Bits==IntPtr.Zero||bitmap.BitsPerPixel!=32)throw new Exception("Menu icon is not an alpha-aware 32-bit DIB");
        var pixels=new byte[bitmap.Stride*bitmap.Height];Marshal.Copy(bitmap.Bits,pixels,0,pixels.Length);
        int visible=0;for(int i=3;i<pixels.Length;i+=4)if(pixels[i]>0)visible++;
        if(visible==0)throw new Exception("Menu icon is completely transparent");
        LastIcon=new IconInfo{Width=bitmap.Width,Height=bitmap.Height,Stride=bitmap.Stride,BitsPerPixel=bitmap.BitsPerPixel,VisiblePixels=visible};
        IconPixels=pixels;
    }
    [ComImport,Guid("000214E8-0000-0000-C000-000000000046"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IShellExtInit {void Initialize(IntPtr folder,IntPtr data,IntPtr key);}
    [ComImport,Guid("00000001-0000-0000-C000-000000000046"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IClassFactory {void CreateInstance(IntPtr outer,ref Guid iid,out IntPtr value);void LockServer(int locked);}
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]delegate int GetClass(ref Guid clsid,ref Guid iid,out IntPtr value);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]delegate int CanUnload();
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern IntPtr LoadLibrary(string path);
    [DllImport("kernel32.dll",CharSet=CharSet.Ansi)]static extern IntPtr GetProcAddress(IntPtr module,string name);
    [DllImport("kernel32.dll")]static extern bool FreeLibrary(IntPtr module);
    delegate bool EnumWindow(IntPtr window,IntPtr value);
    [DllImport("user32.dll")]static extern bool EnumWindows(EnumWindow callback,IntPtr value);
    [DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr window,out uint process);
    [DllImport("user32.dll")]static extern bool EnumChildWindows(IntPtr window,EnumWindow callback,IntPtr value);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr window,StringBuilder text,int count);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetWindowText(IntPtr window,StringBuilder text,int count);
    public static bool IsProgressWindow(long handle) {
        var window=(IntPtr)handle;
        var title=new StringBuilder(256);GetWindowText(window,title,title.Capacity);
        if(title.ToString()!="MediaConvertor")return false;
        var name=new StringBuilder(256);GetClassName(window,name,name.Capacity);
        if(name.ToString()!="#32770")return false;
        uint process;GetWindowThreadProcessId(window,out process);
        try {using(var owner=System.Diagnostics.Process.GetProcessById((int)process)) {
            if(owner.ProcessName!="mediaconvertor")return false;
        }}catch(ArgumentException){return false;}
        bool found=false;
        EnumChildWindows(window,(child,value)=>{
            var childClass=new StringBuilder(256);GetClassName(child,childClass,childClass.Capacity);
            if(childClass.ToString()=="msctls_progress32"){found=true;return false;}
            return true;
        },IntPtr.Zero);
        return found;
    }
    sealed class PendingWindow {public uint Process;public long Seen;}
    static readonly Dictionary<long,PendingWindow> pendingWindows=new Dictionary<long,PendingWindow>();
    public static long[] UnexpectedConverterWindows() {
        var result=new List<long>();
        var visible=new HashSet<long>(VisibleConverterWindows());
        foreach(long stale in new List<long>(pendingWindows.Keys))if(!visible.Contains(stale))pendingWindows.Remove(stale);
        foreach(long handle in visible) {
            var window=(IntPtr)handle;
            if(!IsWindowVisible(window))continue;
            if(IsProgressWindow(handle)){pendingWindows.Remove(handle);continue;}
            uint process;GetWindowThreadProcessId(window,out process);
            var name=new StringBuilder(256);GetClassName(window,name,name.Capacity);
            if(process==0||name.Length==0||!IsWindowVisible(window))continue;
            // The system dialog constructs/destroys its DirectUI children on another thread.
            // Give a new dialog a short initialization/teardown interval before rejecting it.
            if(name.ToString()=="#32770") {
                bool converter=false;
                try {using(var owner=System.Diagnostics.Process.GetProcessById((int)process)){converter=owner.ProcessName=="mediaconvertor";}}catch(ArgumentException){}
                if(converter) {
                    PendingWindow pending;
                    if(!pendingWindows.TryGetValue(handle,out pending)||pending.Process!=process) {
                        pending=new PendingWindow{Process=process,Seen=Environment.TickCount64};pendingWindows[handle]=pending;
                    }
                    if(Environment.TickCount64-pending.Seen<250)continue;
                }
            }
            result.Add(handle);
        }
        return result.ToArray();
    }
    public static long[] VisibleConverterWindows() {
        var result=new List<long>();
        EnumWindows((window,value)=>{
            if(!IsWindowVisible(window))return true;
            uint process;GetWindowThreadProcessId(window,out process);
            try {using(var owner=System.Diagnostics.Process.GetProcessById((int)process)) {
                string name=owner.ProcessName;
                if(name=="mediaconvertor"||name=="ffprobe"||name=="ffmpeg"||name.StartsWith("soffice",StringComparison.OrdinalIgnoreCase)||name.Equals("WerFault",StringComparison.OrdinalIgnoreCase))result.Add(window.ToInt64());
            }}catch(ArgumentException){}
            return true;
        },IntPtr.Zero);
        return result.ToArray();
    }
    [ComImport,Guid("000214E6-0000-0000-C000-000000000046"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IShellFolder {
        void ParseDisplayName(IntPtr owner,IntPtr binding,[MarshalAs(UnmanagedType.LPWStr)]string name,ref uint eaten,out IntPtr pidl,ref uint attributes);
        void EnumObjects(IntPtr owner,uint flags,out IntPtr enumerator);
        void BindToObject(IntPtr pidl,IntPtr context,ref Guid iid,out IntPtr value);
        void BindToStorage(IntPtr pidl,IntPtr context,ref Guid iid,out IntPtr value);
        [PreserveSig]int CompareIDs(IntPtr flags,IntPtr first,IntPtr second);
        void CreateViewObject(IntPtr owner,ref Guid iid,out IntPtr value);
        void GetAttributesOf(uint count,[MarshalAs(UnmanagedType.LPArray,SizeParamIndex=0)]IntPtr[] children,ref uint attributes);
        void GetUIObjectOf(IntPtr owner,uint count,[MarshalAs(UnmanagedType.LPArray,SizeParamIndex=1)]IntPtr[] children,ref Guid iid,IntPtr reserved,out IntPtr value);
    }
    [ComImport,Guid("000214E4-0000-0000-C000-000000000046"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IContextMenu {
        [PreserveSig]int QueryContextMenu(IntPtr menu,uint index,uint first,uint last,uint flags);
        void InvokeCommand(ref CommandInfo command);
        void GetCommandString(UIntPtr command,uint flags,IntPtr reserved,IntPtr text,uint count);
    }
    [ComImport,Guid("BCFCE0A0-EC17-11D0-8D10-00A0C90F2719"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IContextMenu3 {
        [PreserveSig]int QueryContextMenu(IntPtr menu,uint index,uint first,uint last,uint flags);
        void InvokeCommand(ref CommandInfo command);
        void GetCommandString(UIntPtr command,uint flags,IntPtr reserved,IntPtr text,uint count);
        void HandleMenuMsg(uint message,IntPtr wparam,IntPtr lparam);
        void HandleMenuMsg2(uint message,IntPtr wparam,IntPtr lparam,out IntPtr result);
    }
    [StructLayout(LayoutKind.Sequential)]
    struct CommandInfo { public uint Size,Mask;public IntPtr Owner,Verb,Parameters,Directory;public int Show;public uint Hotkey;public IntPtr Icon; }
    public sealed class Item { public string Text; public uint Command; public override string ToString(){return Text;} }
    [DllImport("shell32.dll",CharSet=CharSet.Unicode)]static extern int SHParseDisplayName(string name,IntPtr context,out IntPtr pidl,uint flags,out uint attributes);
    [DllImport("shell32.dll")]static extern int SHBindToParent(IntPtr pidl,ref Guid iid,[MarshalAs(UnmanagedType.Interface)]out IShellFolder folder,out IntPtr child);
    [DllImport("ole32.dll")]static extern void CoTaskMemFree(IntPtr value);
    [DllImport("user32.dll")]static extern IntPtr CreatePopupMenu();
    [DllImport("user32.dll")]static extern bool DestroyMenu(IntPtr menu);
    [DllImport("user32.dll")]static extern int GetMenuItemCount(IntPtr menu);
    [DllImport("user32.dll")]static extern IntPtr GetSubMenu(IntPtr menu,int index);
    [DllImport("user32.dll")]static extern uint GetMenuItemID(IntPtr menu,int index);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetMenuString(IntPtr menu,uint item,StringBuilder text,int count,uint flags);
    static string Label(IntPtr menu,int index){var value=new StringBuilder(512);GetMenuString(menu,(uint)index,value,value.Capacity,0x400);return value.ToString().Replace("&","");}
    static void Collect(IContextMenu context,IntPtr menu,int position,List<Item> items,int depth) {
        if(depth>8)throw new Exception("Unexpected shell menu nesting");
        try {IntPtr result;((IContextMenu3)context).HandleMenuMsg2(0x117,menu,(IntPtr)position,out result);}catch(InvalidCastException){}
        catch(COMException error){if(GetMenuItemCount(menu)<=0)throw new Exception("Initialize empty nested popup depth="+depth+", position="+position+", HRESULT="+error.HResult.ToString("X8"),error);}
        catch(NotImplementedException){if(GetMenuItemCount(menu)<=0)throw;}
        for(int index=0;index<GetMenuItemCount(menu);index++) {
            string text=Label(menu,index);if(String.IsNullOrEmpty(text))continue;
            IntPtr child=GetSubMenu(menu,index);
            if(child!=IntPtr.Zero)Collect(context,child,index,items,depth+1);
            else items.Add(new Item{Text=text,Command=GetMenuItemID(menu,index)});
        }
    }
    public static Item[] Inspect(string path,string invokePrefix) {
        IntPtr pidl=IntPtr.Zero,menu=IntPtr.Zero;IShellFolder folder=null;IContextMenu context=null;
        try {
            uint attributes;Marshal.ThrowExceptionForHR(SHParseDisplayName(path,IntPtr.Zero,out pidl,0,out attributes));
            Guid iid=new Guid("000214E6-0000-0000-C000-000000000046");IntPtr child;
            Marshal.ThrowExceptionForHR(SHBindToParent(pidl,ref iid,out folder,out child));
            iid=new Guid("000214E4-0000-0000-C000-000000000046");IntPtr value;
            folder.GetUIObjectOf(IntPtr.Zero,1,new[]{child},ref iid,IntPtr.Zero,out value);
            try {context=(IContextMenu)Marshal.GetObjectForIUnknown(value);}finally{Marshal.Release(value);}
            menu=CreatePopupMenu();Marshal.ThrowExceptionForHR(context.QueryContextMenu(menu,0,1,0x7fff,0));
            IntPtr submenu=IntPtr.Zero;
            for(int index=0;index<GetMenuItemCount(menu);index++)if(Label(menu,index).Contains("MediaConvertor")){CaptureIcon(menu,index);submenu=GetSubMenu(menu,index);break;}
            if(submenu==IntPtr.Zero)throw new Exception("MediaConvertor cascading menu was not found");
            var items=new List<Item>();
            Collect(context,submenu,0,items,0);
            if(!String.IsNullOrEmpty(invokePrefix)){
                Item selected=items.Find(item=>item.Text==invokePrefix||item.Text.StartsWith(invokePrefix+" (",StringComparison.Ordinal));
                if(selected==null||selected.Command==0xffffffff)throw new Exception("Requested format was not in the actual menu: "+invokePrefix);
                var command=new CommandInfo{Size=(uint)Marshal.SizeOf(typeof(CommandInfo)),Verb=(IntPtr)(selected.Command-1),Show=0};
                try {context.InvokeCommand(ref command);}
                catch(COMException error){throw new Exception("Invoke "+selected.Text+", id="+selected.Command+", HRESULT="+error.HResult.ToString("X8"),error);}
            }
            return items.ToArray();
        }finally{
            if(menu!=IntPtr.Zero)DestroyMenu(menu);
            if(context!=null)Marshal.FinalReleaseComObject(context);
            if(folder!=null)Marshal.FinalReleaseComObject(folder);
            if(pidl!=IntPtr.Zero)CoTaskMemFree(pidl);
        }
    }
    public static Item[] ProbeHandler(string path,string dll,string invokePrefix) {
        IntPtr module=IntPtr.Zero,pidl=IntPtr.Zero,menu=IntPtr.Zero,data=IntPtr.Zero;
        IShellFolder folder=null;IClassFactory factory=null;IContextMenu context=null;CanUnload canUnload=null;
        try {
            module=LoadLibrary(dll);if(module==IntPtr.Zero)throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
            var getClass=(GetClass)Marshal.GetDelegateForFunctionPointer(GetProcAddress(module,"DllGetClassObject"),typeof(GetClass));
            canUnload=(CanUnload)Marshal.GetDelegateForFunctionPointer(GetProcAddress(module,"DllCanUnloadNow"),typeof(CanUnload));
            Guid clsid=new Guid("49004889-9FA4-45A7-ADDC-0616EC5DC00A"),iid=new Guid("00000001-0000-0000-C000-000000000046");IntPtr value;
            Marshal.ThrowExceptionForHR(getClass(ref clsid,ref iid,out value));
            try {factory=(IClassFactory)Marshal.GetObjectForIUnknown(value);}finally{Marshal.Release(value);}
            factory.LockServer(1);if(canUnload()!=1)throw new Exception("Locked COM DLL claims it can unload");factory.LockServer(0);
            iid=new Guid("000214E4-0000-0000-C000-000000000046");factory.CreateInstance(IntPtr.Zero,ref iid,out value);
            try {context=(IContextMenu)Marshal.GetObjectForIUnknown(value);}finally{Marshal.Release(value);}
            uint attributes;Marshal.ThrowExceptionForHR(SHParseDisplayName(path,IntPtr.Zero,out pidl,0,out attributes));
            iid=new Guid("000214E6-0000-0000-C000-000000000046");IntPtr child;
            Marshal.ThrowExceptionForHR(SHBindToParent(pidl,ref iid,out folder,out child));
            iid=new Guid("0000010E-0000-0000-C000-000000000046");folder.GetUIObjectOf(IntPtr.Zero,1,new[]{child},ref iid,IntPtr.Zero,out data);
            ((IShellExtInit)context).Initialize(IntPtr.Zero,data,IntPtr.Zero);
            menu=CreatePopupMenu();Marshal.ThrowExceptionForHR(context.QueryContextMenu(menu,0,1,0x7fff,0));
            if(GetMenuItemCount(menu)==0)return new Item[0];
            CaptureIcon(menu,0);
            var items=new List<Item>();Collect(context,GetSubMenu(menu,0),0,items,0);
            if(!String.IsNullOrEmpty(invokePrefix)){
                var selected=items.Find(item=>item.Text==invokePrefix||item.Text.StartsWith(invokePrefix+" (",StringComparison.Ordinal));
                if(selected==null)throw new Exception("Missing handler command: "+invokePrefix);
                var command=new CommandInfo{Size=(uint)Marshal.SizeOf(typeof(CommandInfo)),Verb=(IntPtr)(selected.Command-1),Show=0};
                context.InvokeCommand(ref command);
            }
            return items.ToArray();
        }finally{
            if(menu!=IntPtr.Zero)DestroyMenu(menu);
            if(data!=IntPtr.Zero)Marshal.Release(data);
            if(context!=null)Marshal.FinalReleaseComObject(context);
            if(factory!=null)Marshal.FinalReleaseComObject(factory);
            if(folder!=null)Marshal.FinalReleaseComObject(folder);
            if(pidl!=IntPtr.Zero)CoTaskMemFree(pidl);
            if(module!=IntPtr.Zero){if(canUnload!=null&&canUnload()!=0)throw new Exception("COM objects leaked; DLL cannot unload");FreeLibrary(module);}
        }
    }
}
