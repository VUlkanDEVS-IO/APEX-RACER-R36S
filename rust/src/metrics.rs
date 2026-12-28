//! Low-overhead event and dispatch telemetry.
use std::time::{Duration,Instant};
#[derive(Clone,Copy,Debug,Default)]
pub struct MetricsSnapshot {
    pub events:u64,pub input_events:u64,pub batches:u64,pub coalesced_moves:u64,pub max_batch:u64,
    pub max_latency_us:u64,pub mean_latency_us:u64,pub events_per_second:u64,pub input_events_per_second:u64,pub batches_per_second:u64,
}
pub struct Metrics {
    window:Instant,events:u64,input_events:u64,batches:u64,window_events:u64,window_input_events:u64,window_batches:u64,
    coalesced:u64,max_batch:u64,max_latency:u64,latency_sum:u128,latency_samples:u64,
}
impl Default for Metrics{fn default()->Self{Self::new()}}
impl Metrics{
    pub fn new()->Self{Self{window:Instant::now(),events:0,input_events:0,batches:0,window_events:0,window_input_events:0,window_batches:0,coalesced:0,max_batch:0,max_latency:0,latency_sum:0,latency_samples:0}}
    pub fn record_input(&mut self,count:usize){self.input_events+=count as u64;self.window_input_events+=count as u64;}
    pub fn record_batch(&mut self,count:usize,latency:Duration,coalesced:u64){
        self.batches+=1;self.events+=count as u64;self.window_batches+=1;self.window_events+=count as u64;self.coalesced+=coalesced;
        self.max_batch=self.max_batch.max(count as u64);
        let us=latency.as_micros().min(u64::MAX as u128) as u64;
        self.max_latency=self.max_latency.max(us);self.latency_sum+=us as u128;self.latency_samples+=1;
    }
    pub fn snapshot(&mut self)->MetricsSnapshot{
        let elapsed=self.window.elapsed().as_secs_f64().max(0.001);
        let result=MetricsSnapshot{
            events:self.events,input_events:self.input_events,batches:self.batches,coalesced_moves:self.coalesced,max_batch:self.max_batch,
            max_latency_us:self.max_latency,
            mean_latency_us:if self.latency_samples==0{0}else{(self.latency_sum/self.latency_samples as u128) as u64},
            events_per_second:(self.window_events as f64/elapsed) as u64,
            input_events_per_second:(self.window_input_events as f64/elapsed) as u64,
            batches_per_second:(self.window_batches as f64/elapsed) as u64,
        };
        self.window=Instant::now();self.window_events=0;self.window_input_events=0;self.window_batches=0;result
    }
}
