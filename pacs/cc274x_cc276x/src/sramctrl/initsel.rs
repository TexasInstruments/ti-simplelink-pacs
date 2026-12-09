#[doc = "Register `INITSEL` reader"]
pub type R = crate::R<InitselSpec>;
#[doc = "Register `INITSEL` writer"]
pub type W = crate::W<InitselSpec>;
#[doc = "Field `SEL` reader - Bank Select. Bit\\[0\\]:Bank-0 Bit\\[1\\]:Bank-1 ... Bit\\[n\\]:Bank-n"]
pub type SelR = crate::FieldReader<u16>;
#[doc = "Field `SEL` writer - Bank Select. Bit\\[0\\]:Bank-0 Bit\\[1\\]:Bank-1 ... Bit\\[n\\]:Bank-n"]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - Bank Select. Bit\\[0\\]:Bank-0 Bit\\[1\\]:Bank-1 ... Bit\\[n\\]:Bank-n"]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Bank Select. Bit\\[0\\]:Bank-0 Bit\\[1\\]:Bank-1 ... Bit\\[n\\]:Bank-n"]
    #[inline(always)]
    pub fn sel(&mut self) -> SelW<'_, InitselSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "Initilizataion Select Register.\n\nYou can [`read`](crate::Reg::read) this register and get [`initsel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`initsel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InitselSpec;
impl crate::RegisterSpec for InitselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`initsel::R`](R) reader structure"]
impl crate::Readable for InitselSpec {}
#[doc = "`write(|w| ..)` method takes [`initsel::W`](W) writer structure"]
impl crate::Writable for InitselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INITSEL to value 0"]
impl crate::Resettable for InitselSpec {}
