#[doc = "Register `DEMPHAC5_DEMPHAC4` reader"]
pub type R = crate::R<Demphac5Demphac4Spec>;
#[doc = "Register `DEMPHAC5_DEMPHAC4` writer"]
pub type W = crate::W<Demphac5Demphac4Spec>;
#[doc = "Field `TR150` reader - Internal. Only to be used through TI provided API."]
pub type Tr150R = crate::FieldReader<u16>;
#[doc = "Field `TR150` writer - Internal. Only to be used through TI provided API."]
pub type Tr150W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `TR3116` reader - Internal. Only to be used through TI provided API."]
pub type Tr3116R = crate::FieldReader<u16>;
#[doc = "Field `TR3116` writer - Internal. Only to be used through TI provided API."]
pub type Tr3116W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr150(&self) -> Tr150R {
        Tr150R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr3116(&self) -> Tr3116R {
        Tr3116R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr150(&mut self) -> Tr150W<'_, Demphac5Demphac4Spec> {
        Tr150W::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr3116(&mut self) -> Tr3116W<'_, Demphac5Demphac4Spec> {
        Tr3116W::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac5_demphac4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac5_demphac4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac5Demphac4Spec;
impl crate::RegisterSpec for Demphac5Demphac4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac5_demphac4::R`](R) reader structure"]
impl crate::Readable for Demphac5Demphac4Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac5_demphac4::W`](W) writer structure"]
impl crate::Writable for Demphac5Demphac4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC5_DEMPHAC4 to value 0"]
impl crate::Resettable for Demphac5Demphac4Spec {}
