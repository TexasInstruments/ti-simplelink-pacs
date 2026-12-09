#[doc = "Register `WEPRB3` reader"]
pub type R = crate::R<Weprb3Spec>;
#[doc = "Register `WEPRB3` writer"]
pub type W = crate::W<Weprb3Spec>;
#[doc = "Field `VAL` reader - Flash write/erase protection configuration value."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Flash write/erase protection configuration value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Flash write/erase protection configuration value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Flash write/erase protection configuration value."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, Weprb3Spec> {
        ValW::new(self, 0)
    }
}
#[doc = "Write Erase Protect Main Bank 3. This register allows physical bank 3 main region sectors to be protected from program and erase. Each bit corresponds to a group of 8 sectors.\n\nYou can [`read`](crate::Reg::read) this register and get [`weprb3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`weprb3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Weprb3Spec;
impl crate::RegisterSpec for Weprb3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`weprb3::R`](R) reader structure"]
impl crate::Readable for Weprb3Spec {}
#[doc = "`write(|w| ..)` method takes [`weprb3::W`](W) writer structure"]
impl crate::Writable for Weprb3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WEPRB3 to value 0xffff_ffff"]
impl crate::Resettable for Weprb3Spec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}
