#[doc = "Register `DEMC1BE10` reader"]
pub type R = crate::R<Demc1be10Spec>;
#[doc = "Register `DEMC1BE10` writer"]
pub type W = crate::W<Demc1be10Spec>;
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
#[doc = "Field `CASCCONF` writer - Internal. Only to be used through TI provided API."]
pub type CascconfW<'a, REG> = crate::FieldWriter<'a, REG, 3, Cascconf>;
impl<'a, REG> CascconfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn single2(self) -> &'a mut crate::W<REG> {
        self.variant(Cascconf::Single2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn serial2(self) -> &'a mut crate::W<REG> {
        self.variant(Cascconf::Serial2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn single(self) -> &'a mut crate::W<REG> {
        self.variant(Cascconf::Single)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn parallel(self) -> &'a mut crate::W<REG> {
        self.variant(Cascconf::Parallel)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn serial(self) -> &'a mut crate::W<REG> {
        self.variant(Cascconf::Serial)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Cascconf::Disabled)
    }
}
#[doc = "Field `MASKD` reader - Internal. Only to be used through TI provided API."]
pub type MaskdR = crate::FieldReader;
#[doc = "Field `MASKD` writer - Internal. Only to be used through TI provided API."]
pub type MaskdW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `MASKE` reader - Internal. Only to be used through TI provided API."]
pub type MaskeR = crate::FieldReader;
#[doc = "Field `MASKE` writer - Internal. Only to be used through TI provided API."]
pub type MaskeW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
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
#[doc = "Field `PEAKCONFCF` writer - Internal. Only to be used through TI provided API."]
pub type PeakconfcfW<'a, REG> = crate::FieldWriter<'a, REG, 2, Peakconfcf>;
impl<'a, REG> PeakconfcfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bestab(self) -> &'a mut crate::W<REG> {
        self.variant(Peakconfcf::Bestab)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn best(self) -> &'a mut crate::W<REG> {
        self.variant(Peakconfcf::Best)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn thresh(self) -> &'a mut crate::W<REG> {
        self.variant(Peakconfcf::Thresh)
    }
}
#[doc = "Field `PEAKCONFG` reader - Internal. Only to be used through TI provided API."]
pub type PeakconfgR = crate::BitReader;
#[doc = "Field `PEAKCONFG` writer - Internal. Only to be used through TI provided API."]
pub type PeakconfgW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cascconf(&self) -> CascconfR {
        CascconfR::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maskd(&self) -> MaskdR {
        MaskdR::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maske(&self) -> MaskeR {
        MaskeR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 13:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakconfcf(&self) -> PeakconfcfR {
        PeakconfcfR::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakconfg(&self) -> PeakconfgR {
        PeakconfgR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cascconf(&mut self) -> CascconfW<'_, Demc1be10Spec> {
        CascconfW::new(self, 0)
    }
    #[doc = "Bits 3:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maskd(&mut self) -> MaskdW<'_, Demc1be10Spec> {
        MaskdW::new(self, 3)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn maske(&mut self) -> MaskeW<'_, Demc1be10Spec> {
        MaskeW::new(self, 8)
    }
    #[doc = "Bits 13:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakconfcf(&mut self) -> PeakconfcfW<'_, Demc1be10Spec> {
        PeakconfcfW::new(self, 13)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakconfg(&mut self) -> PeakconfgW<'_, Demc1be10Spec> {
        PeakconfgW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be10::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demc1be10::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be10Spec;
impl crate::RegisterSpec for Demc1be10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be10::R`](R) reader structure"]
impl crate::Readable for Demc1be10Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1be10::W`](W) writer structure"]
impl crate::Writable for Demc1be10Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMC1BE10 to value 0"]
impl crate::Resettable for Demc1be10Spec {}
