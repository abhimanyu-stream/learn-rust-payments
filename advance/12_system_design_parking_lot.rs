// Java: ParkingLotSystem.java, ParkingLotMultipleFloors.java, RealHotelSystemDesign.java,
//       GymSystem.java, LoudoGame.java
// Rust: multi-floor parking lot system design — demonstrates OOP via traits,
//       enums, Arc<Mutex<T>> for concurrent state, and builder pattern.
//       A common system-design interview question for Rust architect roles.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// ── Domain types ──────────────────────────────────────────────────────────────
#[derive(Debug, Clone, PartialEq)]
enum VehicleType { Motorcycle, Car, Bus }

#[derive(Debug, Clone, PartialEq)]
enum SlotSize { Small, Medium, Large }

impl SlotSize {
    fn fits(&self, v: &VehicleType) -> bool {
        match (self, v) {
            (SlotSize::Small,  VehicleType::Motorcycle) => true,
            (SlotSize::Medium, VehicleType::Car)        => true,
            (SlotSize::Large,  VehicleType::Bus)        => true,
            (SlotSize::Large,  VehicleType::Car)        => true,  // large fits car too
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
struct Vehicle {
    plate:        String,
    vehicle_type: VehicleType,
}

#[derive(Debug, Clone)]
struct ParkingSlot {
    id:           String,
    floor:        u32,
    size:         SlotSize,
    occupied_by:  Option<Vehicle>,
}

impl ParkingSlot {
    fn new(id: &str, floor: u32, size: SlotSize) -> Self {
        ParkingSlot { id: id.into(), floor, size, occupied_by: None }
    }
    fn is_free(&self) -> bool { self.occupied_by.is_none() }
}

// ── ParkingLot ────────────────────────────────────────────────────────────────
struct ParkingLot {
    name:   String,
    slots:  Vec<Arc<Mutex<ParkingSlot>>>,
    ledger: HashMap<String, String>,  // plate → slot_id
}

impl ParkingLot {
    fn new(name: &str) -> Self {
        ParkingLot { name: name.into(), slots: Vec::new(), ledger: HashMap::new() }
    }

    fn add_slot(&mut self, slot: ParkingSlot) {
        self.slots.push(Arc::new(Mutex::new(slot)));
    }

    fn park(&mut self, vehicle: Vehicle) -> Result<String, String> {
        if self.ledger.contains_key(&vehicle.plate) {
            return Err(format!("{} already parked", vehicle.plate));
        }
        for arc in &self.slots {
            let mut slot = arc.lock().unwrap();
            if slot.is_free() && slot.size.fits(&vehicle.vehicle_type) {
                let slot_id = slot.id.clone();
                println!("   Parked {} ({:?}) at slot {} (floor {})",
                         vehicle.plate, vehicle.vehicle_type, slot_id, slot.floor);
                self.ledger.insert(vehicle.plate.clone(), slot_id.clone());
                slot.occupied_by = Some(vehicle);
                return Ok(slot_id);
            }
        }
        Err(format!("No available slot for {:?}", vehicle.vehicle_type))
    }

    fn unpark(&mut self, plate: &str) -> Result<String, String> {
        let slot_id = self.ledger.remove(plate)
            .ok_or_else(|| format!("{} not found", plate))?;
        for arc in &self.slots {
            let mut slot = arc.lock().unwrap();
            if slot.id == slot_id {
                slot.occupied_by = None;
                println!("   Unparked {} from slot {}", plate, slot_id);
                return Ok(slot_id);
            }
        }
        Err("Slot not found".into())
    }

    fn status(&self) {
        let total = self.slots.len();
        let occupied = self.slots.iter()
            .filter(|s| !s.lock().unwrap().is_free()).count();
        println!("   [{}] total={} occupied={} free={}", self.name, total, occupied, total - occupied);
    }

    fn available_slots(&self) -> Vec<String> {
        self.slots.iter()
            .filter(|s| s.lock().unwrap().is_free())
            .map(|s| s.lock().unwrap().id.clone())
            .collect()
    }
}

// ── Multi-floor builder ───────────────────────────────────────────────────────
struct ParkingLotBuilder {
    name:   String,
    floors: u32,
    slots_per_floor: u32,
}

impl ParkingLotBuilder {
    fn new(name: &str) -> Self { ParkingLotBuilder { name: name.into(), floors: 1, slots_per_floor: 10 } }
    fn floors(mut self, f: u32) -> Self { self.floors = f; self }
    fn slots_per_floor(mut self, s: u32) -> Self { self.slots_per_floor = s; self }

    fn build(self) -> ParkingLot {
        let mut lot = ParkingLot::new(&self.name);
        for floor in 1..=self.floors {
            let n = self.slots_per_floor;
            // first 20% small, 60% medium, 20% large
            for i in 1..=n {
                let size = if i <= n / 5         { SlotSize::Small }
                           else if i <= 4 * n / 5 { SlotSize::Medium }
                           else                    { SlotSize::Large };
                lot.add_slot(ParkingSlot::new(&format!("F{}-S{:02}", floor, i), floor, size));
            }
        }
        lot
    }
}

fn main() {
    // Build a 3-floor parking lot
    let mut lot = ParkingLotBuilder::new("City Mall Parking")
        .floors(3)
        .slots_per_floor(10)
        .build();

    println!("1. Initial status:");
    lot.status();

    println!("\n2. Parking vehicles:");
    let vehicles = vec![
        Vehicle { plate: "MH12-AB-1234".into(), vehicle_type: VehicleType::Car },
        Vehicle { plate: "MH12-CD-5678".into(), vehicle_type: VehicleType::Motorcycle },
        Vehicle { plate: "MH12-EF-9012".into(), vehicle_type: VehicleType::Bus },
        Vehicle { plate: "MH12-GH-3456".into(), vehicle_type: VehicleType::Car },
        Vehicle { plate: "MH12-IJ-7890".into(), vehicle_type: VehicleType::Car },
    ];
    for v in vehicles {
        match lot.park(v) {
            Ok(slot)  => {},
            Err(e)    => println!("   ERROR: {}", e),
        }
    }

    println!("\n3. Status after parking:");
    lot.status();

    println!("\n4. Unparking:");
    lot.unpark("MH12-AB-1234").unwrap();
    lot.unpark("MH12-EF-9012").unwrap();

    println!("\n5. Status after unparking:");
    lot.status();

    println!("\n6. Available slots (first 5): {:?}",
             lot.available_slots().into_iter().take(5).collect::<Vec<_>>());

    println!("\n7. Park same vehicle twice (error handling):");
    let v = Vehicle { plate: "MH12-CD-5678".into(), vehicle_type: VehicleType::Motorcycle };
    println!("   {:?}", lot.park(v));
}
