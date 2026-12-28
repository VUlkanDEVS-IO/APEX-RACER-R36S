//! Type-B multitouch lifecycle with independent tracking IDs.
//! Repeated MOVE events are coalesced per slot; Down/Up edges are never coalesced.
use crate::MAX_CONTACTS;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContactEvent {
    Down { slot: u8, tracking_id: i32, x: u16, y: u16 },
    Move { slot: u8, x: u16, y: u16 },
    Up { slot: u8, tracking_id: i32 },
}
#[derive(Clone, Copy, Debug)]
struct Contact { active: bool, tracking_id: i32, x: u16, y: u16 }

pub struct TouchEngine {
    width: u16,
    height: u16,
    max_contacts: usize,
    contacts: [Contact; MAX_CONTACTS],
    next_tracking_id: i32,
    pending: Vec<ContactEvent>,
    coalesced_moves:u64,
}
impl TouchEngine {
    pub fn new(width: u16, height: u16, max_contacts: usize) -> Result<Self, &'static str> {
        if width == 0 || height == 0 || max_contacts == 0 || max_contacts > MAX_CONTACTS {
            return Err("invalid touchscreen geometry or contact count");
        }
        Ok(Self {
            width, height, max_contacts,
            contacts: [Contact { active:false, tracking_id:-1, x:0, y:0 }; MAX_CONTACTS],
            next_tracking_id: 1,
            pending: Vec::with_capacity(max_contacts * 2),
            coalesced_moves:0,
        })
    }
    pub fn down(&mut self, slot: usize, x: i32, y: i32) -> Result<i32, &'static str> {
        if slot >= self.max_contacts { return Err("contact slot exceeds configured limit"); }
        if self.contacts[slot].active { return Err("contact already active"); }
        let x = x.clamp(0, self.width as i32 - 1) as u16;
        let y = y.clamp(0, self.height as i32 - 1) as u16;
        let id = self.next_tracking_id;
        self.next_tracking_id = self.next_tracking_id.wrapping_add(1).max(1);
        self.contacts[slot] = Contact { active:true, tracking_id:id, x, y };
        self.pending.push(ContactEvent::Down { slot:slot as u8, tracking_id:id, x, y });
        Ok(id)
    }
    pub fn move_to(&mut self, slot: usize, x: i32, y: i32) -> Result<(), &'static str> {
        if slot >= self.max_contacts || !self.contacts[slot].active {
            return Err("contact is not active");
        }
        let x = x.clamp(0, self.width as i32 - 1) as u16;
        let y = y.clamp(0, self.height as i32 - 1) as u16;
        let c = &mut self.contacts[slot];
        if c.x == x && c.y == y { return Ok(()); }
        c.x=x; c.y=y;
        // Only replace a trailing move for this slot; never cross a lifecycle edge.
        if let Some(last) = self.pending.iter_mut().rev().take_while(|e| {
            !matches!(e, ContactEvent::Down { slot:s, .. } | ContactEvent::Up { slot:s, .. } if *s == slot as u8)
        }).find(|e| matches!(e, ContactEvent::Move { slot:s, .. } if *s == slot as u8)) {
            *last = ContactEvent::Move { slot:slot as u8, x, y };
            self.coalesced_moves+=1;
        } else {
            self.pending.push(ContactEvent::Move { slot:slot as u8, x, y });
        }
        Ok(())
    }
    pub fn up(&mut self, slot: usize) -> Result<(), &'static str> {
        if slot >= self.max_contacts || !self.contacts[slot].active {
            return Err("contact is not active");
        }
        let c = &mut self.contacts[slot];
        self.pending.push(ContactEvent::Up { slot:slot as u8, tracking_id:c.tracking_id });
        c.active=false;
        Ok(())
    }
    pub fn release_all(&mut self) {
        for slot in 0..self.max_contacts {
            if self.contacts[slot].active { let _ = self.up(slot); }
        }
    }
    pub fn active_count(&self) -> usize { self.contacts.iter().take(self.max_contacts).filter(|c| c.active).count() }
    pub fn drain(&mut self) -> Vec<ContactEvent> { std::mem::take(&mut self.pending) }
    pub fn take_coalesced_moves(&mut self)->u64 { let n=self.coalesced_moves;self.coalesced_moves=0;n }
}
