#[doc = "Register `B2TRMC0` reader"]
pub type R = crate::R<B2trmc0Spec>;
#[doc = "Register `B2TRMC0` writer"]
pub type W = crate::W<B2trmc0Spec>;
#[doc = "Field `VAL` reader - Flash bank trim value."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Flash bank trim value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Flash bank trim value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Flash bank trim value."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, B2trmc0Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "FLASH Bank 2 Trim \\[31:0\\]. This register stores different bank trims. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::Reg::read) this register and get [`b2trmc0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`b2trmc0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct B2trmc0Spec;
impl crate::RegisterSpec for B2trmc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`b2trmc0::R`](R) reader structure"]
impl crate::Readable for B2trmc0Spec {}
#[doc = "`write(|w| ..)` method takes [`b2trmc0::W`](W) writer structure"]
impl crate::Writable for B2trmc0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets B2TRMC0 to value 0"]
impl crate::Resettable for B2trmc0Spec {}
