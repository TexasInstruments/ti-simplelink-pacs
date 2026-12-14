#[doc = "Register `B2TRMC1` reader"]
pub type R = crate::R<B2trmc1Spec>;
#[doc = "Register `B2TRMC1` writer"]
pub type W = crate::W<B2trmc1Spec>;
#[doc = "Field `VAL` reader - Flash bank trim value."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Flash bank trim value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
impl R {
    #[doc = "Bits 0:27 - Flash bank trim value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:27 - Flash bank trim value."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, B2trmc1Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "FLASH Bank 2 Trim \\[59:32\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::Reg::read) this register and get [`b2trmc1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`b2trmc1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct B2trmc1Spec;
impl crate::RegisterSpec for B2trmc1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`b2trmc1::R`](R) reader structure"]
impl crate::Readable for B2trmc1Spec {}
#[doc = "`write(|w| ..)` method takes [`b2trmc1::W`](W) writer structure"]
impl crate::Writable for B2trmc1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets B2TRMC1 to value 0"]
impl crate::Resettable for B2trmc1Spec {}
