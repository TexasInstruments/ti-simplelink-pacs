#[doc = "Register `LIFECYC` reader"]
pub type R = crate::R<LifecycSpec>;
#[doc = "Register `LIFECYC` writer"]
pub type W = crate::W<LifecycSpec>;
#[doc = "Device life cycle value.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Val {
    #[doc = "255: Illegal"]
    LcycleIllegal = 255,
    #[doc = "6: Re-test"]
    LcycleRetest = 6,
    #[doc = "5: Production device"]
    LcycleProddev = 5,
    #[doc = "4: Engineering device"]
    LcycleEngrdev = 4,
    #[doc = "3: Test Final Test"]
    LcycleTestft = 3,
    #[doc = "2: Test Production Test"]
    LcycleTestpt = 2,
    #[doc = "1: First birthday"]
    Lcycle1stbday = 1,
    #[doc = "0: Possible first birthday"]
    LcyclePossible1stbday = 0,
}
impl From<Val> for u8 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u8;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Device life cycle value."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            255 => Some(Val::LcycleIllegal),
            6 => Some(Val::LcycleRetest),
            5 => Some(Val::LcycleProddev),
            4 => Some(Val::LcycleEngrdev),
            3 => Some(Val::LcycleTestft),
            2 => Some(Val::LcycleTestpt),
            1 => Some(Val::Lcycle1stbday),
            0 => Some(Val::LcyclePossible1stbday),
            _ => None,
        }
    }
    #[doc = "Illegal"]
    #[inline(always)]
    pub fn is_lcycle_illegal(&self) -> bool {
        *self == Val::LcycleIllegal
    }
    #[doc = "Re-test"]
    #[inline(always)]
    pub fn is_lcycle_retest(&self) -> bool {
        *self == Val::LcycleRetest
    }
    #[doc = "Production device"]
    #[inline(always)]
    pub fn is_lcycle_proddev(&self) -> bool {
        *self == Val::LcycleProddev
    }
    #[doc = "Engineering device"]
    #[inline(always)]
    pub fn is_lcycle_engrdev(&self) -> bool {
        *self == Val::LcycleEngrdev
    }
    #[doc = "Test Final Test"]
    #[inline(always)]
    pub fn is_lcycle_testft(&self) -> bool {
        *self == Val::LcycleTestft
    }
    #[doc = "Test Production Test"]
    #[inline(always)]
    pub fn is_lcycle_testpt(&self) -> bool {
        *self == Val::LcycleTestpt
    }
    #[doc = "First birthday"]
    #[inline(always)]
    pub fn is_lcycle_1stbday(&self) -> bool {
        *self == Val::Lcycle1stbday
    }
    #[doc = "Possible first birthday"]
    #[inline(always)]
    pub fn is_lcycle_possible_1stbday(&self) -> bool {
        *self == Val::LcyclePossible1stbday
    }
}
#[doc = "Field `VAL` writer - Device life cycle value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 8, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Illegal"]
    #[inline(always)]
    pub fn lcycle_illegal(self) -> &'a mut crate::W<REG> {
        self.variant(Val::LcycleIllegal)
    }
    #[doc = "Re-test"]
    #[inline(always)]
    pub fn lcycle_retest(self) -> &'a mut crate::W<REG> {
        self.variant(Val::LcycleRetest)
    }
    #[doc = "Production device"]
    #[inline(always)]
    pub fn lcycle_proddev(self) -> &'a mut crate::W<REG> {
        self.variant(Val::LcycleProddev)
    }
    #[doc = "Engineering device"]
    #[inline(always)]
    pub fn lcycle_engrdev(self) -> &'a mut crate::W<REG> {
        self.variant(Val::LcycleEngrdev)
    }
    #[doc = "Test Final Test"]
    #[inline(always)]
    pub fn lcycle_testft(self) -> &'a mut crate::W<REG> {
        self.variant(Val::LcycleTestft)
    }
    #[doc = "Test Production Test"]
    #[inline(always)]
    pub fn lcycle_testpt(self) -> &'a mut crate::W<REG> {
        self.variant(Val::LcycleTestpt)
    }
    #[doc = "First birthday"]
    #[inline(always)]
    pub fn lcycle_1stbday(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Lcycle1stbday)
    }
    #[doc = "Possible first birthday"]
    #[inline(always)]
    pub fn lcycle_possible_1stbday(self) -> &'a mut crate::W<REG> {
        self.variant(Val::LcyclePossible1stbday)
    }
}
impl R {
    #[doc = "Bits 0:7 - Device life cycle value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Device life cycle value."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, LifecycSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "This register is programmed by boot code with device life cycle information\n\nYou can [`read`](crate::Reg::read) this register and get [`lifecyc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lifecyc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LifecycSpec;
impl crate::RegisterSpec for LifecycSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lifecyc::R`](R) reader structure"]
impl crate::Readable for LifecycSpec {}
#[doc = "`write(|w| ..)` method takes [`lifecyc::W`](W) writer structure"]
impl crate::Writable for LifecycSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LIFECYC to value 0"]
impl crate::Resettable for LifecycSpec {}
