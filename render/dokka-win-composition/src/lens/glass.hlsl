// Cristal líquido en una pasada: reducción, desenfoque gaussiano y lente (ley de Snell) con
// separación de colores, saturación y filo de luz.
//
// Sombreador trasladado de WacOS (rust-teste/shell/src/backdrop_gpu.rs). Su aviso de licencia:
//
// MIT License
//
// Copyright (c) 2026 Luxxx
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of the WacOS original source code (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

Texture2D T0 : register(t0);
SamplerState S0 : register(s0);
cbuffer C : register(b0) { float4 a; float4 b; float4 c; float4 d; float4 e; float4 f; float4 g; };
struct V { float4 pos : SV_Position; };
V vs(uint id : SV_VertexID) {
    V o;
    float2 uv = float2((id << 1) & 2, id & 2);
    o.pos = float4(uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return o;
}
float4 ps_down(V i) : SV_Target {
    float2 s = a.xy + i.pos.xy * a.z;
    float3 r;
    if (a.z > 3.0) {
        r = T0.SampleLevel(S0, (s + float2(-1, -1)) * b.xy, 0).rgb + T0.SampleLevel(S0, (s + float2(1, -1)) * b.xy, 0).rgb
          + T0.SampleLevel(S0, (s + float2(-1, 1)) * b.xy, 0).rgb + T0.SampleLevel(S0, (s + float2(1, 1)) * b.xy, 0).rgb;
        r *= 0.25;
    } else {
        r = T0.SampleLevel(S0, s * b.xy, 0).rgb;
    }
    return float4(r, 1);
}
float3 sample_at(float2 q) { return T0.SampleLevel(S0, clamp(q, 0.5, b.zw - 0.5) * b.xy, 0).rgb; }
float4 ps_blur(V i) : SV_Target {
    float2 p = i.pos.xy;
    float sg = max(a.z, 0.01);
    int n = (int)a.w;
    float3 acc = sample_at(p);
    float ws = 1;
    [loop] for (int k = 1; k <= n; k += 2) {
        float w1 = exp(-(k * k) / (2 * sg * sg));
        float w2 = exp(-((k + 1) * (k + 1)) / (2 * sg * sg));
        float w = w1 + w2;
        float o = (k * w1 + (k + 1) * w2) / w;
        acc += w * (sample_at(p + a.xy * o) + sample_at(p - a.xy * o));
        ws += 2 * w;
    }
    return float4(acc / ws, 1);
}
float slope_at(float t) {
    float x = max(t, 1e-4);
    float u = 1 - x;
    float u3 = u * u * u;
    return u3 / pow(max(1 - u3 * u, 1e-6), 0.75) * 2.5;
}
float snell(float t) {
    float th = atan(slope_at(t));
    float tr = asin(sin(th) / 1.5);
    return tan(th - tr);
}
float3 backdrop(float2 q) { return T0.SampleLevel(S0, clamp(q / c.z, 0.5, d.zw - 0.5) * d.xy, 0).rgb; }
float4 ps_glass(V i) : SV_Target {
    float2 p = i.pos.xy;
    float2 hs = a.xy * 0.5;
    float r = min(a.z, min(hs.x, hs.y));
    float2 cp = p - hs;
    float2 q = abs(cp) - (hs - r);
    float sd;
    float2 n;
    if (q.x > 0 && q.y > 0) {
        float l = length(q);
        sd = l - r;
        n = q / max(l, 1e-4);
    } else if (q.x > q.y) {
        sd = q.x - r;
        n = float2(1, 0);
    } else {
        sd = q.y - r;
        n = float2(0, 1);
    }
    n *= float2(cp.x < 0 ? -1 : 1, cp.y < 0 ? -1 : 1);
    float cov = saturate(0.5 - sd);
    float dd = max(-sd, 0);
    float t = saturate(dd / max(a.w, 1e-3));
    float2 D = -n * (b.x * snell(t) / b.y);
    D += clamp(-cp * c.w, -f.z, f.z);
    float2 base = p + c.xy;
    float3 col = float3(backdrop(base + D * (1 + b.z)).r, backdrop(base + D).g, backdrop(base + D * (1 - b.z)).b);
    float3 w709 = float3(0.2126, 0.7152, 0.0722);
    float lum = dot(col, w709);
    col = saturate(lerp(lum.xxx, col, b.w) + e.z);
    float l2 = max(dot(col, w709), 1e-3);
    col = saturate(col + (lerp(g.x, g.y, l2) - l2) * f.w);
    float px = e.x;
    float2 L = normalize(f.xy);
    float an = dot(n, L);
    float light = 0.10 + 0.90 * pow(max(an, 0), 2) + 0.50 * pow(max(-an, 0), 2);
    float thread = exp(-dd / (0.5 * px));
    float inner = dd < e.w ? (1 - dd / e.w) : 0;
    float al = saturate((0.85 * thread + 0.12 * inner * inner) * light * e.y);
    col = lerp(col, float3(1, 1, 1), al);
    return float4(col * cov, cov);
}
