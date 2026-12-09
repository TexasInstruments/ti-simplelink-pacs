#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    desc: Desc,
    descex: Descex,
    _reserved2: [u8; 0x5c],
    dtb: Dtb,
    _reserved3: [u8; 0x039c],
    rtccptsel: Rtccptsel,
    _reserved4: [u8; 0x03f8],
    wkupmask: Wkupmask,
}
impl RegisterBlock {
    #[doc = "0x00 - This register identifies the peripheral"]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x04 - This register identifies the configuration of the peripheral"]
    #[inline(always)]
    pub const fn descex(&self) -> &Descex {
        &self.descex
    }
    #[doc = "0x64 - This bit field is used to select DTB mux digital inputs"]
    #[inline(always)]
    pub const fn dtb(&self) -> &Dtb {
        &self.dtb
    }
    #[doc = "0x404 - Output Selection for CPU Interrupt RTCCPT"]
    #[inline(always)]
    pub const fn rtccptsel(&self) -> &Rtccptsel {
        &self.rtccptsel
    }
    #[doc = "0x800 - WAKEUP Mask"]
    #[inline(always)]
    pub const fn wkupmask(&self) -> &Wkupmask {
        &self.wkupmask
    }
}
#[doc = "DESC (r) register accessor: This register identifies the peripheral\n\nYou can [`read`](crate::Reg::read) this register and get [`desc::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`] module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "This register identifies the peripheral"]
pub mod desc;
#[doc = "DESCEX (r) register accessor: This register identifies the configuration of the peripheral\n\nYou can [`read`](crate::Reg::read) this register and get [`descex::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@descex`] module"]
#[doc(alias = "DESCEX")]
pub type Descex = crate::Reg<descex::DescexSpec>;
#[doc = "This register identifies the configuration of the peripheral"]
pub mod descex;
#[doc = "DTB (rw) register accessor: This bit field is used to select DTB mux digital inputs\n\nYou can [`read`](crate::Reg::read) this register and get [`dtb::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dtb::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dtb`] module"]
#[doc(alias = "DTB")]
pub type Dtb = crate::Reg<dtb::DtbSpec>;
#[doc = "This bit field is used to select DTB mux digital inputs"]
pub mod dtb;
#[doc = "RTCCPTSEL (rw) register accessor: Output Selection for CPU Interrupt RTCCPT\n\nYou can [`read`](crate::Reg::read) this register and get [`rtccptsel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtccptsel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtccptsel`] module"]
#[doc(alias = "RTCCPTSEL")]
pub type Rtccptsel = crate::Reg<rtccptsel::RtccptselSpec>;
#[doc = "Output Selection for CPU Interrupt RTCCPT"]
pub mod rtccptsel;
#[doc = "WKUPMASK (rw) register accessor: WAKEUP Mask\n\nYou can [`read`](crate::Reg::read) this register and get [`wkupmask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wkupmask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wkupmask`] module"]
#[doc(alias = "WKUPMASK")]
pub type Wkupmask = crate::Reg<wkupmask::WkupmaskSpec>;
#[doc = "WAKEUP Mask"]
pub mod wkupmask;
