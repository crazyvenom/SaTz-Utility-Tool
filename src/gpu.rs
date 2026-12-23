// NVIDIA support is optional. Load only the driver copy in System32.
use libloading::Library;
use std::{ffi::{c_char,c_void,CStr},ptr};
type Handle=*mut c_void;
type Status=i32;
#[repr(C)]
#[derive(Default)]
struct Util { graphics:u32, memory:u32 }
#[repr(C)]
#[derive(Default)]
struct Memory { total:u64, free:u64, used:u64 }

pub struct Gpu { dll:Library, device:Handle, pub name:String }
impl Gpu {
    pub fn open()->Option<Self>{
        // The handle stays on the UI thread. Each function follows the NVML C ABI.
        unsafe {
            let dll=Library::new(crate::system::dir().join("nvml.dll")).ok()?;
            let init=dll.get::<unsafe extern "C" fn()->Status>(b"nvmlInit_v2\0").ok()?;
            let find=dll.get::<unsafe extern "C" fn(u32,*mut Handle)->Status>(b"nvmlDeviceGetHandleByIndex_v2\0").ok()?;
            let name=dll.get::<unsafe extern "C" fn(Handle,*mut c_char,u32)->Status>(b"nvmlDeviceGetName\0").ok()?;
            if init()!=0{return None}
            let mut device=ptr::null_mut();
            if find(0,&mut device)!=0 || device.is_null(){
                if let Ok(stop)=dll.get::<unsafe extern "C" fn()->Status>(b"nvmlShutdown\0"){stop();}
                return None
            }
            let mut buffer=[0 as c_char;128];
            name(device,buffer.as_mut_ptr(),127);
            let label=CStr::from_ptr(buffer.as_ptr()).to_string_lossy().into_owned();
            Some(Self{dll,device,name:label})
        }
    }
    pub fn usage(&self)->Option<f64>{
        unsafe {
            let read=self.dll.get::<unsafe extern "C" fn(Handle,*mut Util)->Status>(b"nvmlDeviceGetUtilizationRates\0").ok()?;
            let mut u=Util::default();
            (read(self.device,&mut u)==0).then_some(u.graphics as f64)
        }
    }
    pub fn details(&self)->String{
        let mut result=self.name.clone();
        unsafe {
            if let Ok(read)=self.dll.get::<unsafe extern "C" fn(Handle,*mut Memory)->Status>(b"nvmlDeviceGetMemoryInfo\0"){
                let mut m=Memory::default();
                if read(self.device,&mut m)==0 {result+=&format!("\nVRAM   {} / {} MiB",m.used>>20,m.total>>20);}
            }
            for (sym,label,unit) in [("nvmlDeviceGetTemperature","GPU temperature","°C"),("nvmlDeviceGetClockInfo","Graphics clock","MHz")]{
                if let Ok(read)=self.dll.get::<unsafe extern "C" fn(Handle,u32,*mut u32)->Status>(sym.as_bytes()){
                    let mut n=0;
                    if read(self.device,0,&mut n)==0{result+=&format!("\n{label}   {n} {unit}")}
                }
            }
            for (sym,label,unit) in [("nvmlDeviceGetFanSpeed","Fan","%"),("nvmlDeviceGetPowerUsage","Power","mW")]{
                if let Ok(read)=self.dll.get::<unsafe extern "C" fn(Handle,*mut u32)->Status>(sym.as_bytes()){
                    let mut n=0;
                    if read(self.device,&mut n)==0{result+=&format!("\n{label}   {n} {unit}")}
                }
            }
        }
        result
    }
}
impl Drop for Gpu {
    fn drop(&mut self){unsafe{if let Ok(stop)=self.dll.get::<unsafe extern "C" fn()->Status>(b"nvmlShutdown\0"){stop();}}}
}

impl Gpu{
    pub fn thermal(&self)->[Option<f64>;3]{
        let mut values=[None;3];
        unsafe{
            for (i,sym) in ["nvmlDeviceGetTemperature","nvmlDeviceGetClockInfo"].iter().enumerate(){
                if let Ok(read)=self.dll.get::<unsafe extern "C" fn(Handle,u32,*mut u32)->Status>(sym.as_bytes()){
                    let mut value=0;
                    if read(self.device,0,&mut value)==0{values[i]=Some(value as f64)}
                }
            }
            if let Ok(read)=self.dll.get::<unsafe extern "C" fn(Handle,*mut Memory)->Status>(b"nvmlDeviceGetMemoryInfo\0"){
                let mut m=Memory::default();
                if read(self.device,&mut m)==0 && m.total>0 && m.used<=m.total{
                    values[2]=Some(100.*m.used as f64/m.total as f64)
                }
            }
        }
        values
    }
}
