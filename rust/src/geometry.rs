//! Calibrated coordinate transforms for the 640x480 panel.
//! Order: raw axis calibration -> normalized panel coordinates -> rotation -> clamp.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rotation { Deg0, Deg90, Deg180, Deg270 }
#[derive(Clone, Copy, Debug)]
pub struct AxisCalibration { pub min:i32, pub center:i32, pub max:i32, pub invert:bool }
impl AxisCalibration {
    pub fn normalize(self, raw:i32, extent:u16) -> u16 {
        if extent <= 1 || self.min >= self.center || self.center >= self.max { return 0; }
        let value = raw.clamp(self.min,self.max);
        let half = if value < self.center {
            (value-self.center) as f64 / (self.center-self.min) as f64
        } else {
            (value-self.center) as f64 / (self.max-self.center) as f64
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
}
impl ScreenTransform {
    pub fn r36s_default() -> Self {
        Self {
            raw_x:AxisCalibration{min:-1800,center:0,max:1800,invert:false},
            raw_y:AxisCalibration{min:-1800,center:0,max:1800,invert:true},
            width:640,height:480,rotation:Rotation::Deg0,swap_xy:false,
        }
    }
    pub fn map(&self, raw_x:i32, raw_y:i32) -> (u16,u16) {
        let (mut x,mut y) = if self.swap_xy {
            (self.raw_y.normalize(raw_y,self.width),self.raw_x.normalize(raw_x,self.height))
        } else {
            (self.raw_x.normalize(raw_x,self.width),self.raw_y.normalize(raw_y,self.height))
        };
        match self.rotation {
            Rotation::Deg0 => {},
            Rotation::Deg90 => { let old=x; x=self.width-1-y.min(self.width-1); y=old.min(self.height-1); },
            Rotation::Deg180 => { x=self.width-1-x; y=self.height-1-y; },
            Rotation::Deg270 => { let old=x; x=y.min(self.width-1); y=self.height-1-old.min(self.height-1); },
        }
        (x.min(self.width-1),y.min(self.height-1))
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
        let a=AxisCalibration{min:10,center:10,max:10,invert:false};
        assert_eq!(a.normalize(100,640),0);
    }
}
