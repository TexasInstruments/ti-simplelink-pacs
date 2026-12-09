#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    desc: Desc,
    _reserved1: [u8; 0x60],
    dtb: Dtb,
    _reserved2: [u8; 0x98],
    cfg: Cfg,
    initsel: Initsel,
    inittrig: Inittrig,
    initstat: Initstat,
    pardbg: Pardbg,
    erraddr: Erraddr,
}
impl RegisterBlock {
    #[doc = "0x00 - This register identifies the peripheral"]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x64 - This bit field is used to select DTB mux digital inputs"]
    #[inline(always)]
    pub const fn dtb(&self) -> &Dtb {
        &self.dtb
    }
    #[doc = "0x100 - Configuration Register"]
    #[inline(always)]
    pub const fn cfg(&self) -> &Cfg {
        &self.cfg
    }
    #[doc = "0x104 - Initilizataion Select Register."]
    #[inline(always)]
    pub const fn initsel(&self) -> &Initsel {
        &self.initsel
    }
    #[doc = "0x108 - Initilizataion Trigger Register"]
    #[inline(always)]
    pub const fn inittrig(&self) -> &Inittrig {
        &self.inittrig
    }
    #[doc = "0x10c - Initilizataion Status"]
    #[inline(always)]
    pub const fn initstat(&self) -> &Initstat {
        &self.initstat
    }
    #[doc = "0x110 - Parity error check debug address setting"]
    #[inline(always)]
    pub const fn pardbg(&self) -> &Pardbg {
        &self.pardbg
    }
    #[doc = "0x114 - Error Address"]
    #[inline(always)]
    pub const fn erraddr(&self) -> &Erraddr {
        &self.erraddr
    }
}
#[doc = "DESC (r) register accessor: This register identifies the peripheral\n\nYou can [`read`](crate::Reg::read) this register and get [`desc::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`] module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "This register identifies the peripheral"]
pub mod desc;
#[doc = "DTB (rw) register accessor: This bit field is used to select DTB mux digital inputs\n\nYou can [`read`](crate::Reg::read) this register and get [`dtb::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dtb::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtb`] module"]
#[doc(alias = "DTB")]
pub type Dtb = crate::Reg<dtb::DtbSpec>;
#[doc = "This bit field is used to select DTB mux digital inputs"]
pub mod dtb;
#[doc = "CFG (rw) register accessor: Configuration Register\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cfg`] module"]
#[doc(alias = "CFG")]
pub type Cfg = crate::Reg<cfg::CfgSpec>;
#[doc = "Configuration Register"]
pub mod cfg;
#[doc = "INITSEL (rw) register accessor: Initilizataion Select Register.\n\nYou can [`read`](crate::Reg::read) this register and get [`initsel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`initsel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@initsel`] module"]
#[doc(alias = "INITSEL")]
pub type Initsel = crate::Reg<initsel::InitselSpec>;
#[doc = "Initilizataion Select Register."]
pub mod initsel;
#[doc = "INITTRIG (rw) register accessor: Initilizataion Trigger Register\n\nYou can [`read`](crate::Reg::read) this register and get [`inittrig::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`inittrig::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@inittrig`] module"]
#[doc(alias = "INITTRIG")]
pub type Inittrig = crate::Reg<inittrig::InittrigSpec>;
#[doc = "Initilizataion Trigger Register"]
pub mod inittrig;
#[doc = "INITSTAT (r) register accessor: Initilizataion Status\n\nYou can [`read`](crate::Reg::read) this register and get [`initstat::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@initstat`] module"]
#[doc(alias = "INITSTAT")]
pub type Initstat = crate::Reg<initstat::InitstatSpec>;
#[doc = "Initilizataion Status"]
pub mod initstat;
#[doc = "PARDBG (rw) register accessor: Parity error check debug address setting\n\nYou can [`read`](crate::Reg::read) this register and get [`pardbg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pardbg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pardbg`] module"]
#[doc(alias = "PARDBG")]
pub type Pardbg = crate::Reg<pardbg::PardbgSpec>;
#[doc = "Parity error check debug address setting"]
pub mod pardbg;
#[doc = "ERRADDR (r) register accessor: Error Address\n\nYou can [`read`](crate::Reg::read) this register and get [`erraddr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@erraddr`] module"]
#[doc(alias = "ERRADDR")]
pub type Erraddr = crate::Reg<erraddr::ErraddrSpec>;
#[doc = "Error Address"]
pub mod erraddr;
