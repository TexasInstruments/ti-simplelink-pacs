#[doc = "Register `DEMC1BE10_DEMC1BE9` reader"]
pub type R = crate::R<Demc1be10Demc1be9Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cascconf {
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Single2 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Serial2 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Single = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Parallel = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Serial = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Disabled = 0,
}
impl From<Cascconf> for u8 {
    #[inline(always)]
    fn from(variant: Cascconf) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cascconf {
    type Ux = u8;
}
impl crate::IsEnum for Cascconf {}
#[doc = "Field `CASCCONF` reader - Internal. Only to be used through TI provided API."]
pub type CascconfR = crate::FieldReader<Cascconf>;
impl CascconfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cascconf> {
        match self.bits {
            5 => Some(Cascconf::Single2),
            4 => Some(Cascconf::Serial2),
            3 => Some(Cascconf::Single),
            2 => Some(Cascconf::Parallel),
            1 => Some(Cascconf::Serial),
            0 => Some(Cascconf::Disabled),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_single2(&self) -> bool {
        *self == Cascconf::Single2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_serial2(&self) -> bool {
        *self == Cascconf::Serial2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == Cascconf::Single
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_parallel(&self) -> bool {
        *self == Cascconf::Parallel
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_serial(&self) -> bool {
        *self == Cascconf::Serial
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Cascconf::Disabled
    }
}
#[doc = "Field `MASKD` reader - Internal. Only to be used through TI provided API."]
pub type MaskdR = crate::FieldReader;
#[doc = "Field `MASKE` reader - Internal. Only to be used through TI provided API."]
pub type MaskeR = crate::FieldReader;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Peakconfcf {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bestab = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Best = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Thresh = 0,
}
impl From<Peakconfcf> for u8 {
    #[inline(always)]
    fn from(variant: Peakconfcf) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Peakconfcf {
    type Ux = u8;
}
impl crate::IsEnum for Peakconfcf {}
#[doc = "Field `PEAKCONFCF` reader - Internal. Only to be used through TI provided API."]
pub type PeakconfcfR = crate::FieldReader<Peakconfcf>;
impl PeakconfcfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Peakconfcf> {
        match self.bits {
            2 => Some(Peakconfcf::Bestab),
            1 => Some(Peakconfcf::Best),
            0 => Some(Peakconfcf::Thresh),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bestab(&self) -> bool {
        *self == Peakconfcf::Bestab
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_best(&self) -> bool {
        *self == Peakconfcf::Best
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_thresh(&self) -> bool {
        *self == Peakconfcf::Thresh
    }
}
#[doc = "Field `PEAKCONFG` reader - Internal. Only to be used through TI provided API."]
pub type PeakconfgR = crate::BitReader;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cascconf(&self) -> CascconfR {
        CascconfR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maskd(&self) -> MaskdR {
        MaskdR::new(((self.bits >> 19) & 0x1f) as u8)
    }
    #[doc = "Bits 24:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maske(&self) -> MaskeR {
        MaskeR::new(((self.bits >> 24) & 0x1f) as u8)
    }
    #[doc = "Bits 29:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakconfcf(&self) -> PeakconfcfR {
        PeakconfcfR::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakconfg(&self) -> PeakconfgR {
        PeakconfgR::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be10_demc1be9::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be10Demc1be9Spec;
impl crate::RegisterSpec for Demc1be10Demc1be9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be10_demc1be9::R`](R) reader structure"]
impl crate::Readable for Demc1be10Demc1be9Spec {}
#[doc = "`reset()` method sets DEMC1BE10_DEMC1BE9 to value 0"]
impl crate::Resettable for Demc1be10Demc1be9Spec {}
