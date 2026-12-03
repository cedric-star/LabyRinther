use core::hash;

use bevy::prelude::*;
use crate::ingame::inventory::structs::*;
use crate::ingame::items::structs::*;

pub fn apply_click(
    mut held: &mut Option<ItemStack>,//auswahl schwebend am cursor
    mut slot: &mut Option<ItemStack>,//inventarslot, auf den geklickt wird
    left: bool, //ob links oder rechtklick gedrückt wurde
    restriction: Option<EquipSlot>, //ob der inventarslot ein equipmentslot ist
    items: &Items, //item hashmap
) {
    //linksklick: ganzen stack
    if left {
        match (*held, *slot) {
            //itemstack schwebend auf leeren platz ablgegen
            (Some(h), None) => {
                if can_place(restriction, h.id, items) {//nur wenn platzierbar
                    *slot = Some(h); //tauschen
                    *held = None; //schwebende auswahl leeren, sonst dupliziert    
                } 
            }

            //nichts in auswahl -> alle items aus inventar aufnehmen in schwebende anzeige
            (None, Some(s)) => {
                if is_secret(restriction) { return; }

                *held = Some(s); //tauschen
                *slot = None; //slot leeren, sonst wird dupliziert
            }

            //wenn beides voll ist tauschen, wenns die gleichen items sind im inventar ablegen
            (Some(h), Some(s)) => {
                if is_secret(restriction) { return; }

                let Some(max_count) = items.0.get(&h.id).map(|i| i.max_stack) else { return; };

                if h.id == s.id {//wenn items gleich, alles im inventar ablegen, max count berücksichtigen
                    if restriction.is_some() { return; }//gleiches muss nicht mit gleichem ausgetauscht werden, equipmentslots sind eh nur 1 item groß
                    let mut new_held: Option<ItemStack> = None;
                    let mut new_slot: Option<ItemStack> = None;
                    let count = h.count + s.count;

                    if count > max_count { //wenn insgesamt zu viele items für einen slot, dann rest in schwebender anzeige behalten
                        new_held = Some(ItemStack {
                            id: h.id,
                            count: count - max_count
                        });
                        new_slot = Some(ItemStack {
                            id: h.id,
                            count: max_count,
                        });
                    } else {//wenns passt, alles in inventarslot, held slot am cursor ist schon none
                        new_slot = Some(ItemStack {
                            id: h.id,
                            count,
                        });
                    }

                    //neu zuweisen
                    *held = new_held;
                    *slot = new_slot;
                } else { //items in auswahl und slot unterschiedlich -> tauschen
                    if !can_place(restriction, h.id, items) { return; }//nichts tun, wenn nicht platzierbar
                    *held = Some(s);
                    *slot = Some(h);
                }
            }
            (None, None) => {}//wenn in keinen slots irgendetwas drinn...
        }
    } else {//beir rechtklick
        match (*held, *slot) {
            //einzelnes item aus schwebende anzeige in slot ablegen
            (Some(h), None) => {
                //nur wenn platzierbar
                if !can_place(restriction, h.id, items) { return; }

                //von schwebender anzeige eins vom stack abziehen
                let new_held = ItemStack {
                    id: h.id,
                    count: h.count - 1,
                };

                //schwebende anzeige muss none sein, wenn < 1
                if new_held.count < 1 { *held = None; }
                else { *held = Some(new_held); }

                //einzelnes item in leeren slot
                *slot = Some(ItemStack { id: h.id, count: 1 });
            }

            //einzelnes item aus stack in schwebende anzeige holen
            (None, Some(s)) => {
                //wenn ein secret slot, nichts holen
                if is_secret(restriction) { return; }

                //schwebende anzeige auf 1 setzen (von leer)
                *held = Some(ItemStack { id: s.id, count: 1 });

                //neuen slot - 1 item vom stack
                let new_slot = ItemStack {
                    id: s.id,
                    count: s.count - 1,
                };

                //neuen slot auf none, wenn keine items
                if new_slot.count < 1 { *slot = None; }
                else { *slot = Some(new_slot); }
            }

            //in beiden ist etwas drinne
            (Some(h), Some(s)) => {
                //wenn ein secret slot, nichts holen
                if is_secret(restriction) { return; }

                //wenn für equipslot item nicht passt, dann abbrechn
                if !can_place(restriction, h.id, items) { return; }

                //gleiche items -> ein item aufnehmen, aus slot eins entfernen (stackgröße beachten)
                if h.id == s.id {
                    let Some(max_count) = items.0.get(&h.id).map(|i| i.max_stack) else { return; };
                    
                    //wenn bereits max erreicht abbrechen, es wird hier eh nur +1 gerechnet
                    if s.count >= max_count { return; }

                    //inventarslot -1 item im stack, oder none wenn 0 items da
                    let new_slot = ItemStack {
                        id: s.id,
                        count: s.count - 1,
                    };
                    *slot = if new_slot.count < 1 { None} else {
                        Some(new_slot)
                    };

                    //schwebende anzeige +1
                    *held = Some(ItemStack { id: h.id, count: h.count + 1 });

                } else {//verschiedene items einfach tauschen
                    if !can_place(restriction, h.id, items) { return; }//nichts tun, wenn nicht platzierbar
                    *held = Some(s);
                    *slot = Some(h);
                }
            }
            (None, None) => {}
        }

    }
}


fn is_secret(slot: Option<EquipSlot>) -> bool {
    if let Some(res) = slot {
        return matches!(res, EquipSlot::Secret(_));
    } else {
        return false;
    }
}
pub fn can_place(restriction: Option<EquipSlot>, id: ItemId, items: &Items) -> bool {
    restriction.map_or(true, |s| s.accepts(id, items))
}

impl Inventory {
    pub fn row_offset(&self) -> usize { //leere reihen, oben im ui
        MAX_INNER_ROWS.saturating_sub(self.inner_rows.len()) //overflow verhindern, 0
        //return
    }

    //get inv slot by cords
    pub fn slot(&self, x: usize, y: usize) -> Option<&InventorySlot> {
        if y == HOTBAR_ROW {
            return self.hotbar.get(x);
        }
        let r = y.checked_sub(self.row_offset())?; //returnt none bei over/underflow
        self.inner_rows.get(r)?.get(x)
    }

    pub fn slot_mut(&mut self, x: usize, y: usize) -> Option<&mut InventorySlot> {
        if y == HOTBAR_ROW {
            return self.hotbar.get_mut(x);
        }
        let r = y.checked_sub(self.row_offset())?;
        self.inner_rows.get_mut(r)?.get_mut(x)
    }
}

impl Default for Inventory {
    fn default() -> Self {

        let es = InventorySlot { stack: None, };
        let empty_row = [es; 10];
        let mut other_rows = Vec::new();
        other_rows.push(empty_row);
        other_rows.push(empty_row);

        Self {
            hotbar: [
                InventorySlot {stack: Some(ItemStack {
                    id: ItemId::WoddenDagger,
                    count: 1,
                })},
                InventorySlot {stack: Some(ItemStack {
                    id: ItemId::Apple,
                    count: 4,
                })},
                InventorySlot {stack: Some(ItemStack {
                    id: ItemId::IronChest,
                    count: 1,
                })},
                InventorySlot {stack: Some(ItemStack {
                    id: ItemId::WoddenDagger,
                    count: 1,
                })},
                InventorySlot {stack: Some(ItemStack {
                    id: ItemId::MediumDamagePotion,
                    count: 5,
                })},
                InventorySlot {stack: Some(ItemStack {
                    id: ItemId::MediumHealthPotion,
                    count: 4,
                })},
                InventorySlot {stack: Some(ItemStack {
                    id: ItemId::MediumMaxHealthOrb,
                    count: 9,
                })},
                InventorySlot {stack: Some(ItemStack {
                    id: ItemId::IncrementInventoryRowsSecret,
                    count: 2,
                })},
                es.clone(),
                es.clone(),
            ],
            selected: 0,
            inner_rows: other_rows,
        }
    }
}


impl EquipSlot {
    pub fn accepts(self, id: ItemId, items: &Items) -> bool {
        let Some(def) = items.0.get(&id) else { return false; };
        let cats = &def.categories;
        match self {
            EquipSlot::Helm         => cats.contains(&Category::Helm),
            EquipSlot::Chest        => cats.contains(&Category::Chest),
            EquipSlot::Legs         => cats.contains(&Category::Legs),
            EquipSlot::Boots        => cats.contains(&Category::Boots),
            EquipSlot::Usable(_)    => cats.contains(&Category::Usable),
            EquipSlot::Secret(_)    => cats.contains(&Category::Secret),
        }
    }
}