//! Fixed descriptors used only to carry half-precision data (fxceless PR #927).

use std::collections::{BTreeSet, HashSet};

use super::{Fields, Inst, Lower, Operand, Reg, Role, RootType, Source, Value};

impl Lower<'_> {
    /// Whether every operand use reads one 16-bit half as a half float.
    /// Phis carry the value forward and predicated writes preserve old lanes,
    /// so only operand reads count as uses.
    fn read_only_as_halves(&self, value: Value) -> bool {
        let p = self.x.p;
        let mut used = false;
        let mut seen = HashSet::from([value]);
        let mut todo = vec![value];
        while let Some(value) = todo.pop() {
            for block in &p.blocks {
                for phi in block.phis.iter().filter(|phi| phi.args.contains(&value)) {
                    if seen.insert(phi.value) {
                        todo.push(phi.value);
                    }
                }
                for inst in &block.insts {
                    if !inst.reads.iter().any(|read| read.1 == value) {
                        continue;
                    }
                    let operands = crate::ir::operand_reads(p, inst);
                    let regs: Vec<_> = inst
                        .reads
                        .iter()
                        .filter(|read| read.1 == value && operands.contains(&read.0))
                        .map(|read| read.0)
                        .collect();
                    if regs.is_empty() {
                        continue;
                    }
                    used = true;
                    let Fields::Valu(valu) = &inst.fields else {
                        return false;
                    };
                    match inst.name() {
                        "v_cvt_f32_f16" => {}
                        "v_fma_mix_f32" | "v_fma_mixlo_f16" | "v_fma_mixhi_f16" => {
                            if valu.src.iter().enumerate().any(|(index, op)| {
                                matches!(*op, Operand::Vector { reg, .. } if regs.contains(&Reg::V(reg)))
                                    && valu.opsel_hi >> index & 1 == 0
                            }) {
                                return false;
                            }
                        }
                        _ => return false,
                    }
                }
            }
        }
        used
    }

    /// Whether a typed table access transfers halves. The face network uses
    /// d16 directly. The head shader also loads full dwords and interprets
    /// their low halves as floats.
    fn half_access(&self, inst: &Inst) -> bool {
        let Fields::Buffer {
            data: Some(Operand::Vector { reg, .. }),
            format: None,
            ..
        } = inst.fields
        else {
            return false;
        };
        let name = inst.name();
        if name.starts_with("buffer_") && name.contains("_format_d16_") {
            return true;
        }
        let count = match name.strip_prefix("buffer_load_format_") {
            Some("x") => 1,
            Some("xy") => 2,
            Some("xyz") => 3,
            Some("xyzw") => 4,
            _ => return false,
        };
        (0..count).all(|k| {
            inst.write(Reg::V(reg + k))
                .is_some_and(|value| self.read_only_as_halves(value))
        })
    }

    /// The fixed descriptor load's table dword, which can lie past the
    /// beginning of its declared resource range.
    fn table_place(&self, src: &Source) -> Option<(u8, u32)> {
        let Source::Loaded { load, first } = src else {
            return None;
        };
        let address = self.scalar.get(load)?;
        let param = self.x.native.layout.get(address.param)?;
        let dword = address.offset / 4 + u32::from(*first);
        (param.root == RootType::Table && address.dynamic.is_none() && dword % 8 == 0)
            .then_some((param.slot, dword))
    }

    /// Retarget only when every access through the descriptor moves halves.
    /// Leave dynamically indexed tables and mixed-use views as they were.
    pub(super) fn places_read_as_halves(&self) -> BTreeSet<(u8, u32)> {
        let mut halves = BTreeSet::new();
        let mut other = BTreeSet::new();
        let mut picked = HashSet::new();
        for descriptor in &self.x.res.descriptors {
            if descriptor.role == Role::Sampler {
                continue;
            }
            let inst = self
                .x
                .p
                .blocks
                .get(descriptor.site.0)
                .and_then(|block| block.insts.get(descriptor.site.1));
            let half = matches!(descriptor.source, Source::Loaded { .. })
                && inst.is_some_and(|inst| self.half_access(inst));
            for leaf in descriptor.source.leaves() {
                let Source::Loaded { load, .. } = leaf else {
                    continue;
                };
                let Some(address) = self.scalar.get(load) else {
                    continue;
                };
                if address.dynamic.is_some() {
                    if let Some(param) = self.x.native.layout.get(address.param)
                        && param.root == RootType::Table
                    {
                        picked.insert(param.slot);
                    }
                } else if let Some(place) = self.table_place(leaf) {
                    if half {
                        halves.insert(place);
                    } else {
                        other.insert(place);
                    }
                }
            }
        }
        halves.retain(|place| !other.contains(place) && !picked.contains(&place.0));
        halves
    }

    pub(super) fn half_access_place(&self, src: &Source, inst: &Inst) -> Option<(u8, u32)> {
        if self.halves_only.is_empty() {
            return None;
        }
        self.table_place(src)
            .filter(|place| self.halves_only.contains(place) && self.half_access(inst))
    }
}
