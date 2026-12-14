#[doc = "Register `BAUDCOMP` reader"]
pub type R = crate::R<BaudcompSpec>;
#[doc = "Register `BAUDCOMP` writer"]
pub type W = crate::W<BaudcompSpec>;
#[doc = "Field `SCALEVAL` reader - Internal. Only to be used through TI provided API."]
pub type ScalevalR = crate::FieldReader;
#[doc = "Field `SCALEVAL` writer - Internal. Only to be used through TI provided API."]
pub type ScalevalW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `FRAC_SHADOW` reader - Internal. Only to be used through TI provided API."]
pub type FracShadowR = crate::BitReader;
#[doc = "Field `FRAC_SHADOW` writer - Internal. Only to be used through TI provided API."]
pub type FracShadowW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn scaleval(&self) -> ScalevalR {
        ScalevalR::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn frac_shadow(&self) -> FracShadowR {
        FracShadowR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn scaleval(&mut self) -> ScalevalW<'_, BaudcompSpec> {
        ScalevalW::new(self, 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn frac_shadow(&mut self) -> FracShadowW<'_, BaudcompSpec> {
        FracShadowW::new(self, 2)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`baudcomp::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`baudcomp::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BaudcompSpec;
impl crate::RegisterSpec for BaudcompSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`baudcomp::R`](R) reader structure"]
impl crate::Readable for BaudcompSpec {}
#[doc = "`write(|w| ..)` method takes [`baudcomp::W`](W) writer structure"]
impl crate::Writable for BaudcompSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BAUDCOMP to value 0"]
impl crate::Resettable for BaudcompSpec {}
