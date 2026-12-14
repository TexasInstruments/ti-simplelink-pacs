#[doc = "Register `DEMC1BEREF7` reader"]
pub type R = crate::R<Demc1beref7Spec>;
#[doc = "Register `DEMC1BEREF7` writer"]
pub type W = crate::W<Demc1beref7Spec>;
#[doc = "Field `CER31C16` reader - Internal. Only to be used through TI provided API."]
pub type Cer31c16R = crate::FieldReader<u16>;
#[doc = "Field `CER31C16` writer - Internal. Only to be used through TI provided API."]
pub type Cer31c16W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cer31c16(&self) -> Cer31c16R {
        Cer31c16R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cer31c16(&mut self) -> Cer31c16W<'_, Demc1beref7Spec> {
        Cer31c16W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1beref7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demc1beref7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1beref7Spec;
impl crate::RegisterSpec for Demc1beref7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1beref7::R`](R) reader structure"]
impl crate::Readable for Demc1beref7Spec {}
#[doc = "`write(|w| ..)` method takes [`demc1beref7::W`](W) writer structure"]
impl crate::Writable for Demc1beref7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMC1BEREF7 to value 0"]
impl crate::Resettable for Demc1beref7Spec {}
