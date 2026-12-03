/// Memory information.
///
/// Contains data from `memory.current` and `memory.stat`.
#[derive(Debug)]
#[cfg_attr(feature = "test-helpers", derive(PartialEq))]
pub struct MemStats {
    pub current: u64,
    pub inactive_file: u64,
    pub slab_reclaimable: u64,
}

impl MemStats {
    /// Initializes [MemStats] from the contents of the `memory.current` and `memory.stat` files.
    ///
    /// Returns [Option::None] if the format is bad.
    pub fn from_strs(mem_current: &str, mem_stat: &str) -> Option<MemStats> {
        let current = mem_current.trim().parse().ok()?;
        let mut inactive_file = None;
        let mut slab_reclaimable = None;

        for line in mem_stat.lines() {
            let mut parts = line.split_whitespace();

            let Some(key) = parts.next() else {
                continue;
            };

            let Some(value) = parts.next() else {
                continue;
            };

            match key {
                "inactive_file" => inactive_file = Some(value.parse().ok()?),
                "slab_reclaimable" => slab_reclaimable = Some(value.parse().ok()?),
                _ => continue,
            }
        }

        Some(MemStats {
            current,
            inactive_file: inactive_file?,
            slab_reclaimable: slab_reclaimable?,
        })
    }

    /// Returns the amount of easily reclamable memory.
    pub fn reclaimable_memory(&self) -> u64 {
        self.inactive_file
            .checked_add(self.slab_reclaimable)
            .unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty_current() {
        let mem_current = "";
        let mem_stat = MEM_STAT;

        let stats = MemStats::from_strs(mem_current, mem_stat);

        assert!(stats.is_none());
    }

    #[test]
    fn test_parse_empty_stat() {
        let mem_current = "7901982720";
        let mem_stat = "";

        let stats = MemStats::from_strs(mem_current, mem_stat);

        assert!(stats.is_none());
    }

    #[test]
    fn test_parse_complete() {
        let mem_current = "7901982720";
        let mem_stat = MEM_STAT;

        let stats = MemStats::from_strs(mem_current, mem_stat).unwrap();
        assert_eq!(
            stats,
            MemStats {
                current: 7901982720,
                inactive_file: 3048452096,
                slab_reclaimable: 73901944,
            }
        );
    }

    const MEM_STAT: &str = "anon 5451427840
file 2148237312
kernel 148049920
kernel_stack 11452416
pagetables 41828352
sec_pagetables 0
percpu 378216
sock 0
vmalloc 221184
shmem 108482560
zswap 0
zswapped 0
zswap_incomp 0
file_mapped 589889536
file_dirty 249856
file_writeback 0
swapcached 0
anon_thp 1665138688
file_thp 318767104
shmem_thp 0
inactive_anon 0
active_anon 4564258816
inactive_file 3048452096
active_file 0
unevictable 278528
slab_reclaimable 73901944
slab_unreclaimable 19534320
slab 93436264
hugetlb 0
workingset_refault_anon 0
workingset_refault_file 0
workingset_activate_anon 0
workingset_activate_file 0
workingset_restore_anon 0
workingset_restore_file 0
workingset_nodereclaim 0
pgdemote_kswapd 0
pgdemote_direct 0
pgdemote_khugepaged 0
pgdemote_proactive 0
pgsteal_kswapd 0
pgsteal_direct 0
pgsteal_khugepaged 0
pgsteal_proactive 0
pgscan_kswapd 0
pgscan_direct 0
pgscan_khugepaged 0
pgscan_proactive 0
pgrefill 0
pgpromote_success 0
pgscan 0
pgsteal 0
pswpin 0
pswpout 0
pgfault 8858801
pgmajfault 10491
pgactivate 0
pgdeactivate 3529
pglazyfree 452342
pglazyfreed 0
swpin_zero 0
swpout_zero 0
zswpin 0
zswpout 0
zswpwb 0
thp_fault_alloc 9258
thp_collapse_alloc 978
thp_swpout 0
thp_swpout_fallback 0
numa_pages_migrated 0
numa_pte_updates 0
numa_hint_faults 0";
}
