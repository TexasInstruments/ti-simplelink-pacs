#[doc = "Register `DESCEX1` reader"]
pub type R = crate::R<Descex1Spec>;
#[doc = "IP status on device\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hsm {
    #[doc = "1: IP is available"]
    IpAvail = 1,
    #[doc = "0: IP is unavailable"]
    IpUnavail = 0,
}
impl From<Hsm> for bool {
    #[inline(always)]
    fn from(variant: Hsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HSM` reader - IP status on device"]
pub type HsmR = crate::BitReader<Hsm>;
impl HsmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hsm {
        match self.bits {
            true => Hsm::IpAvail,
            false => Hsm::IpUnavail,
        }
    }
    #[doc = "IP is available"]
    #[inline(always)]
    pub fn is_ip_avail(&self) -> bool {
        *self == Hsm::IpAvail
    }
    #[doc = "IP is unavailable"]
    #[inline(always)]
    pub fn is_ip_unavail(&self) -> bool {
        *self == Hsm::IpUnavail
    }
}
#[doc = "IP status on device\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vce {
    #[doc = "1: IP is available"]
    IpAvail = 1,
    #[doc = "0: IP is unavailable"]
    IpUnavail = 0,
}
impl From<Vce> for bool {
    #[inline(always)]
    fn from(variant: Vce) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `VCE` reader - IP status on device"]
pub type VceR = crate::BitReader<Vce>;
impl VceR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Vce {
        match self.bits {
            true => Vce::IpAvail,
            false => Vce::IpUnavail,
        }
    }
    #[doc = "IP is available"]
    #[inline(always)]
    pub fn is_ip_avail(&self) -> bool {
        *self == Vce::IpAvail
    }
    #[doc = "IP is unavailable"]
    #[inline(always)]
    pub fn is_ip_unavail(&self) -> bool {
        *self == Vce::IpUnavail
    }
}
#[doc = "IP status on device\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcan0 {
    #[doc = "1: IP is available"]
    IpAvail = 1,
    #[doc = "0: IP is unavailable"]
    IpUnavail = 0,
}
impl From<Mcan0> for bool {
    #[inline(always)]
    fn from(variant: Mcan0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MCAN0` reader - IP status on device"]
pub type Mcan0R = crate::BitReader<Mcan0>;
impl Mcan0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mcan0 {
        match self.bits {
            true => Mcan0::IpAvail,
            false => Mcan0::IpUnavail,
        }
    }
    #[doc = "IP is available"]
    #[inline(always)]
    pub fn is_ip_avail(&self) -> bool {
        *self == Mcan0::IpAvail
    }
    #[doc = "IP is unavailable"]
    #[inline(always)]
    pub fn is_ip_unavail(&self) -> bool {
        *self == Mcan0::IpUnavail
    }
}
#[doc = "IP status on device\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcan1 {
    #[doc = "1: IP is available"]
    IpAvail = 1,
    #[doc = "0: IP is unavailable"]
    IpUnavail = 0,
}
impl From<Mcan1> for bool {
    #[inline(always)]
    fn from(variant: Mcan1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MCAN1` reader - IP status on device"]
pub type Mcan1R = crate::BitReader<Mcan1>;
impl Mcan1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mcan1 {
        match self.bits {
            true => Mcan1::IpAvail,
            false => Mcan1::IpUnavail,
        }
    }
    #[doc = "IP is available"]
    #[inline(always)]
    pub fn is_ip_avail(&self) -> bool {
        *self == Mcan1::IpAvail
    }
    #[doc = "IP is unavailable"]
    #[inline(always)]
    pub fn is_ip_unavail(&self) -> bool {
        *self == Mcan1::IpUnavail
    }
}
#[doc = "System radio feature availability\n\nValue on reset: 255"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ropt {
    #[doc = "255: All features available"]
    Max = 255,
}
impl From<Ropt> for u8 {
    #[inline(always)]
    fn from(variant: Ropt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ropt {
    type Ux = u8;
}
impl crate::IsEnum for Ropt {}
#[doc = "Field `ROPT` reader - System radio feature availability"]
pub type RoptR = crate::FieldReader<Ropt>;
impl RoptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ropt> {
        match self.bits {
            255 => Some(Ropt::Max),
            _ => None,
        }
    }
    #[doc = "All features available"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Ropt::Max
    }
}
#[doc = "CAN0 IP feature availability\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Canopt0 {
    #[doc = "3: All features available"]
    Max = 3,
}
impl From<Canopt0> for u8 {
    #[inline(always)]
    fn from(variant: Canopt0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Canopt0 {
    type Ux = u8;
}
impl crate::IsEnum for Canopt0 {}
#[doc = "Field `CANOPT0` reader - CAN0 IP feature availability"]
pub type Canopt0R = crate::FieldReader<Canopt0>;
impl Canopt0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Canopt0> {
        match self.bits {
            3 => Some(Canopt0::Max),
            _ => None,
        }
    }
    #[doc = "All features available"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Canopt0::Max
    }
}
#[doc = "HSM IP feature availability.\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hsmopt {
    #[doc = "3: All features available"]
    Max = 3,
}
impl From<Hsmopt> for u8 {
    #[inline(always)]
    fn from(variant: Hsmopt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hsmopt {
    type Ux = u8;
}
impl crate::IsEnum for Hsmopt {}
#[doc = "Field `HSMOPT` reader - HSM IP feature availability."]
pub type HsmoptR = crate::FieldReader<Hsmopt>;
impl HsmoptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hsmopt> {
        match self.bits {
            3 => Some(Hsmopt::Max),
            _ => None,
        }
    }
    #[doc = "All features available"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Hsmopt::Max
    }
}
#[doc = "CAN1 IP feature availablity\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Canopt1 {
    #[doc = "3: All features available."]
    Max = 3,
}
impl From<Canopt1> for u8 {
    #[inline(always)]
    fn from(variant: Canopt1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Canopt1 {
    type Ux = u8;
}
impl crate::IsEnum for Canopt1 {}
#[doc = "Field `CANOPT1` reader - CAN1 IP feature availablity"]
pub type Canopt1R = crate::FieldReader<Canopt1>;
impl Canopt1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Canopt1> {
        match self.bits {
            3 => Some(Canopt1::Max),
            _ => None,
        }
    }
    #[doc = "All features available."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Canopt1::Max
    }
}
#[doc = "System SRAM availability\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sramsz {
    #[doc = "3: SRAM size set to level 3 (Max size)"]
    Sz3 = 3,
    #[doc = "2: SRAM size set to level 2"]
    Sz2 = 2,
    #[doc = "1: SRAM size set to level 1"]
    Sz1 = 1,
    #[doc = "0: SRAM size set to level 0 (Min size)"]
    Sz0 = 0,
}
impl From<Sramsz> for u8 {
    #[inline(always)]
    fn from(variant: Sramsz) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sramsz {
    type Ux = u8;
}
impl crate::IsEnum for Sramsz {}
#[doc = "Field `SRAMSZ` reader - System SRAM availability"]
pub type SramszR = crate::FieldReader<Sramsz>;
impl SramszR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sramsz {
        match self.bits {
            3 => Sramsz::Sz3,
            2 => Sramsz::Sz2,
            1 => Sramsz::Sz1,
            0 => Sramsz::Sz0,
            _ => unreachable!(),
        }
    }
    #[doc = "SRAM size set to level 3 (Max size)"]
    #[inline(always)]
    pub fn is_sz3(&self) -> bool {
        *self == Sramsz::Sz3
    }
    #[doc = "SRAM size set to level 2"]
    #[inline(always)]
    pub fn is_sz2(&self) -> bool {
        *self == Sramsz::Sz2
    }
    #[doc = "SRAM size set to level 1"]
    #[inline(always)]
    pub fn is_sz1(&self) -> bool {
        *self == Sramsz::Sz1
    }
    #[doc = "SRAM size set to level 0 (Min size)"]
    #[inline(always)]
    pub fn is_sz0(&self) -> bool {
        *self == Sramsz::Sz0
    }
}
#[doc = "System flash availability\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Flashsz {
    #[doc = "3: Flash size set to level 3 (Max size)"]
    Sz3 = 3,
    #[doc = "2: Flash size set to level 2"]
    Sz2 = 2,
    #[doc = "1: Flash size set to level 1"]
    Sz1 = 1,
    #[doc = "0: Flash size set to level 0 (Min size)"]
    Sz0 = 0,
}
impl From<Flashsz> for u8 {
    #[inline(always)]
    fn from(variant: Flashsz) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Flashsz {
    type Ux = u8;
}
impl crate::IsEnum for Flashsz {}
#[doc = "Field `FLASHSZ` reader - System flash availability"]
pub type FlashszR = crate::FieldReader<Flashsz>;
impl FlashszR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Flashsz {
        match self.bits {
            3 => Flashsz::Sz3,
            2 => Flashsz::Sz2,
            1 => Flashsz::Sz1,
            0 => Flashsz::Sz0,
            _ => unreachable!(),
        }
    }
    #[doc = "Flash size set to level 3 (Max size)"]
    #[inline(always)]
    pub fn is_sz3(&self) -> bool {
        *self == Flashsz::Sz3
    }
    #[doc = "Flash size set to level 2"]
    #[inline(always)]
    pub fn is_sz2(&self) -> bool {
        *self == Flashsz::Sz2
    }
    #[doc = "Flash size set to level 1"]
    #[inline(always)]
    pub fn is_sz1(&self) -> bool {
        *self == Flashsz::Sz1
    }
    #[doc = "Flash size set to level 0 (Min size)"]
    #[inline(always)]
    pub fn is_sz0(&self) -> bool {
        *self == Flashsz::Sz0
    }
}
impl R {
    #[doc = "Bit 4 - IP status on device"]
    #[inline(always)]
    pub fn hsm(&self) -> HsmR {
        HsmR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - IP status on device"]
    #[inline(always)]
    pub fn vce(&self) -> VceR {
        VceR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - IP status on device"]
    #[inline(always)]
    pub fn mcan0(&self) -> Mcan0R {
        Mcan0R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - IP status on device"]
    #[inline(always)]
    pub fn mcan1(&self) -> Mcan1R {
        Mcan1R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:15 - System radio feature availability"]
    #[inline(always)]
    pub fn ropt(&self) -> RoptR {
        RoptR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 17:18 - CAN0 IP feature availability"]
    #[inline(always)]
    pub fn canopt0(&self) -> Canopt0R {
        Canopt0R::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bits 19:20 - HSM IP feature availability."]
    #[inline(always)]
    pub fn hsmopt(&self) -> HsmoptR {
        HsmoptR::new(((self.bits >> 19) & 3) as u8)
    }
    #[doc = "Bits 21:22 - CAN1 IP feature availablity"]
    #[inline(always)]
    pub fn canopt1(&self) -> Canopt1R {
        Canopt1R::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 28:29 - System SRAM availability"]
    #[inline(always)]
    pub fn sramsz(&self) -> SramszR {
        SramszR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - System flash availability"]
    #[inline(always)]
    pub fn flashsz(&self) -> FlashszR {
        FlashszR::new(((self.bits >> 30) & 3) as u8)
    }
}
#[doc = "Extended Description Register 1. This register shows SVT IP availability, HW features and memory size configuration.\n\nYou can [`read`](crate::Reg::read) this register and get [`descex1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Descex1Spec;
impl crate::RegisterSpec for Descex1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`descex1::R`](R) reader structure"]
impl crate::Readable for Descex1Spec {}
#[doc = "`reset()` method sets DESCEX1 to value 0xf07e_fff0"]
impl crate::Resettable for Descex1Spec {
    const RESET_VALUE: u32 = 0xf07e_fff0;
}
