

using System;
using System.Threading;
using System.Runtime.InteropServices;


[DllImport("protocol.dll", EntryPoint = "init", CallingConvention = CallingConvention.Cdecl)]
public static extern void init();


[DllImport("protocol.dll", EntryPoint = "info", CallingConvention = CallingConvention.Cdecl)]
public static extern string info();





class Program
{


    static void Main()
    {
        //先初始化dll库
        init();
        //找一个tcp工具连接本地ip 的4000端口
        //等待1分钟 通过tcp 
        Thread.Sleep(1 * 60 * 1000);

        (IntPtr stringArrayPtr, int length) = info();
        IntPtr[] stringPointers = new IntPtr[length];
        Marshal.Copy(stringArrayPtr, stringPointers, 0, length);

        for (int i = 0; i < length; i++)
        {
            string str = Marshal.PtrToStringAnsi(stringPointers[i]);
            Console.WriteLine(str);
        }
    }
}
