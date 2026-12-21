import { describe, expect, it } from 'vitest';
import { injectScene } from '../src/editor/export';
describe('static export',()=>{ it('embeds JSON and escapes script closing tags',()=>{ const html = injectScene('<html><body></body></html>',{name:'</script><script>alert(1)</script>'}); expect(html).toContain('id="micro-ue-scene"'); expect(html).not.toContain('</script><script>alert'); expect(html).toContain('\\u003c/script'); }); });
