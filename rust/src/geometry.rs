//! Calibrated coordinate transforms for the 640x480 panel.
//! Order: raw axis calibration -> normalized panel coordinates -> rotation -> clamp.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rotation { Deg0, Deg90, Deg180, Deg270 }
#[derive(Clone, Copy, Debug)]
pub struct AxisCalibration { pub min:i32, pub center:i32, pub max:i32, pub deadzone:i32, pub invert:bool }
impl AxisCalibration {
    pub fn normalize(self, raw:i32, extent:u16) -> u16 {
        if extent <= 1 || self.min >= self.center || self.center >= self.max { return 0; }
        let value = if (raw as i64-self.center as i64).abs() <= self.deadzone.max(0) as i64 { self.center } else { raw.clamp(self.min,self.max) };
        let half = if value < self.center {
            (value as i64-self.center as i64) as f64 / (self.center as i64-self.min as i64) as f64
        } else {
            (value as i64-self.center as i64) as f64 / (self.max as i64-self.center as i64) as f64
        };
        let n = ((half+1.0)*0.5* (extent-1) as f64).round().clamp(0.0,(extent-1) as f64) as u16;
        if self.invert { extent-1-n } else { n }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ScreenTransform {
    pub raw_x: AxisCalibration, pub raw_y: AxisCalibration,
    pub width:u16, pub height:u16, pub rotation:Rotation,
    pub swap_xy:bool,
    pub origin_x:i32,pub origin_y:i32,pub scale_x:f32,pub scale_y:f32,
}
impl ScreenTransform {
    pub fn r36s_default() -> Self {
        Self {
            raw_x:AxisCalibration{min:-1800,center:0,max:1800,deadzone:64,invert:false},
            raw_y:AxisCalibration{min:-1800,center:0,max:1800,deadzone:64,invert:true},
            width:640,height:480,rotation:Rotation::Deg0,swap_xy:false,
            origin_x:0,origin_y:0,scale_x:1.0,scale_y:1.0,
        }
    }
    pub fn map(&self, raw_x:i32, raw_y:i32) -> (u16,u16) {
        let (u,v) = if self.swap_xy {
            (self.raw_y.normalize(raw_y,65535) as f64 / 65534.0,
             self.raw_x.normalize(raw_x,65535) as f64 / 65534.0)
        } else {
            (self.raw_x.normalize(raw_x,65535) as f64 / 65534.0,
             self.raw_y.normalize(raw_y,65535) as f64 / 65534.0)
        };
        let (x,y)=match self.rotation {
            Rotation::Deg0 => (u,v),
            Rotation::Deg90 => (1.0-v,u),
            Rotation::Deg180 => (1.0-u,1.0-v),
            Rotation::Deg270 => (v,1.0-u),
        };
        let sx=self.origin_x as f64+x*(self.width-1) as f64*self.scale_x.max(0.01) as f64;
        let sy=self.origin_y as f64+y*(self.height-1) as f64*self.scale_y.max(0.01) as f64;
        let x=sx.round().clamp(0.0,(self.width-1) as f64) as u16;
        let y=sy.round().clamp(0.0,(self.height-1) as f64) as u16;
        (x,y)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn maps_extremes_and_inversion() {
        let t=ScreenTransform::r36s_default();
        assert_eq!(t.map(-1800,-1800),(0,479));
        assert_eq!(t.map(1800,1800),(639,0));
    }
    #[test] fn invalid_calibration_fails_closed() {
        let a=AxisCalibration{min:10,center:10,max:10,deadzone:0,invert:false};
        assert_eq!(a.normalize(100,640),0);
    }
}

#[cfg(test)]
mod rotation_tests {
    use super::*;
    #[test]
    fn rotation_keeps_all_coordinates_inside_panel() {
        for rotation in [Rotation::Deg0,Rotation::Deg90,Rotation::Deg180,Rotation::Deg270] {
            let mut t=ScreenTransform::r36s_default();t.rotation=rotation;
            for (x,y) in [(-1800,-1800),(0,0),(1800,1800),(900,-900)] {
                let (sx,sy)=t.map(x,y);assert!(sx<640&&sy<480);
            }
        }
    }
}

#[cfg(test)]
mod origin_scale_tests {
    use super::*;
    #[test]
    fn applies_origin_scale_then_clamps() {
        let mut t=ScreenTransform::r36s_default();
        t.origin_x=40;t.origin_y=-20;t.scale_x=0.8;t.scale_y=1.2;
        let (x0,y0)=t.map(-1800,1800);
        assert_eq!(x0,40);assert_eq!(y0,0);
        let (x1,y1)=t.map(1800,-1800);
        assert!(x1<640&&y1<480);
    }
}
