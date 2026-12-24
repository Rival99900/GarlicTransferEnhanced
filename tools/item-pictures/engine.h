// A small renderer for the pictures of the items: every object is written as a
// distance function, then drawn with one key light, a studio around it for the
// metals, soft shadows and ambient occlusion. No model or image of a game.
#pragma once
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <functional>
#include <initializer_list>
#include <string>
#include <thread>
#include <vector>

using std::max;
using std::min;
const float PI = 3.14159265f;

struct V { float x, y, z; };
struct P { float x, y; };
inline V operator+(V a, V b) { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
inline V operator-(V a, V b) { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
inline V operator*(V a, float k) { return {a.x * k, a.y * k, a.z * k}; }
inline V operator*(V a, V b) { return {a.x * b.x, a.y * b.y, a.z * b.z}; }
inline float dot(V a, V b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
inline float len(V a) { return std::sqrt(dot(a, a)); }
inline float len(float x, float y) { return std::sqrt(x * x + y * y); }
inline V norm(V a) { return a * (1 / max(len(a), 1e-9f)); }
inline float clampf(float x, float a = 0, float b = 1) { return x < a ? a : x > b ? b : x; }
inline float mixf(float a, float b, float t) { return a + (b - a) * t; }
inline V mixv(V a, V b, float t) { return a + (b - a) * t; }
inline float smooth(float a, float b, float x) { float t = clampf((x - a) / (b - a)); return t * t * (3 - 2 * t); }

inline V rx(V p, float a) { float c = std::cos(a), s = std::sin(a); return {p.x, c * p.y - s * p.z, s * p.y + c * p.z}; }
inline V ry(V p, float a) { float c = std::cos(a), s = std::sin(a); return {c * p.x + s * p.z, p.y, -s * p.x + c * p.z}; }
inline V rz(V p, float a) { float c = std::cos(a), s = std::sin(a); return {c * p.x - s * p.y, s * p.x + c * p.y, p.z}; }
inline V at(V p, float x, float y, float z = 0) { return {p.x - x, p.y - y, p.z - z}; }
inline V mx(V p) { p.x = std::fabs(p.x); return p; }
inline V mz(V p) { p.z = std::fabs(p.z); return p; }
/// The same thing n times around the y axis.
inline V around(V p, int n, float shift = 0) {
  float a = std::atan2(p.z, p.x) + shift, step = 2 * PI / n, r = len(p.x, p.z);
  a = a - step * std::floor(a / step + .5f);
  return {r * std::cos(a), p.y, r * std::sin(a)};
}
/// The same thing n times around the z axis.
inline V spin(V p, int n, float shift = 0) { V q = around({p.x, p.z, p.y}, n, shift); return {q.x, q.z, q.y}; }

// ---- Noise ----
inline float hash(int x, int y, int z) { uint32_t h = x * 374761393u + y * 668265263u + z * 2147483647u; h = (h ^ (h >> 13)) * 1274126177u; return ((h ^ (h >> 16)) & 0xFFFF) / 65535.f; }
inline float noise(V p) {
  int x = std::floor(p.x), y = std::floor(p.y), z = std::floor(p.z);
  float u = p.x - x, v = p.y - y, w = p.z - z;
  u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); w = w * w * (3 - 2 * w);
  auto h = [&](int a, int b, int c) { return hash(x + a, y + b, z + c); };
  return mixf(mixf(mixf(h(0, 0, 0), h(1, 0, 0), u), mixf(h(0, 1, 0), h(1, 1, 0), u), v), mixf(mixf(h(0, 0, 1), h(1, 0, 1), u), mixf(h(0, 1, 1), h(1, 1, 1), u), v), w);
}
inline float fbm(V p) { return noise(p) * .55f + noise(p * 2.1f) * .28f + noise(p * 4.3f) * .17f; }

// ---- Shapes: the distance to each ----
inline float sph(V p, float r) { return len(p) - r; }
inline float ell(V p, V r) { V a{p.x / r.x, p.y / r.y, p.z / r.z}, b{a.x / r.x, a.y / r.y, a.z / r.z}; float k = len(a), g = len(b); return g < 1e-6f ? -min(r.x, min(r.y, r.z)) : k * (k - 1) / g; }
inline float box(V p, V b, float r = .02f) { V q{std::fabs(p.x) - b.x + r, std::fabs(p.y) - b.y + r, std::fabs(p.z) - b.z + r}; return len(V{max(q.x, 0.f), max(q.y, 0.f), max(q.z, 0.f)}) + min(max(q.x, max(q.y, q.z)), 0.f) - r; }
inline float cyl(V p, float r, float h, float e = .015f) { float a = len(p.x, p.z) - r + e, b = std::fabs(p.y) - h + e; return min(max(a, b), 0.f) + len(max(a, 0.f), max(b, 0.f)) - e; }
/// A cone from r1 (bottom) to r2 (top).
inline float cone(V p, float h, float r1, float r2, float e = .01f) {
  float q = len(p.x, p.z); P k1{r2, h}, k2{r2 - r1, 2 * h};
  P ca{q - min(q, p.y < 0 ? r1 : r2), std::fabs(p.y) - h};
  float t = clampf(((k1.x - q) * k2.x + (k1.y - p.y) * k2.y) / (k2.x * k2.x + k2.y * k2.y));
  P cb{q - k1.x + k2.x * t, p.y - k1.y + k2.y * t};
  float s = cb.x < 0 && ca.y < 0 ? -1 : 1;
  return s * std::sqrt(min(ca.x * ca.x + ca.y * ca.y, cb.x * cb.x + cb.y * cb.y)) - e;
}
/// A rod between two points, r1 thick at the first and r2 at the second.
inline float rod(V p, V a, V b, float r1, float r2 = -1) { if (r2 < 0) r2 = r1; V pa = p - a, ba = b - a; float h = clampf(dot(pa, ba) / max(dot(ba, ba), 1e-9f)); return len(pa - ba * h) - mixf(r1, r2, h); }
inline float tor(V p, float R, float r) { return len(len(p.x, p.z) - R, p.y) - r; }      // around y
inline float torz(V p, float R, float r) { return len(len(p.x, p.y) - R, p.z) - r; }     // facing us
inline float hex(V p, float r, float h) { float x = std::fabs(p.x), z = std::fabs(p.z); return max(max(x * .866f + z * .5f, z) - r, std::fabs(p.y) - h); }
/// A line through several points.
inline float tube(V p, std::initializer_list<V> points, float r1, float r2 = -1) {
  if (r2 < 0) r2 = r1;
  float d = 1e9f; int i = 0, n = (int)points.size() - 1; const V* a = points.begin();
  for (; i < n; i++) d = min(d, rod(p, a[i], a[i + 1], mixf(r1, r2, (float)i / n), mixf(r1, r2, (float)(i + 1) / n)));
  return d;
}
/// A smooth curve a → c pulled by b.
inline float curve(V p, V a, V b, V c, float r1, float r2 = -1, int n = 14) {
  if (r2 < 0) r2 = r1;
  float d = 1e9f; V last = a;
  for (int i = 1; i <= n; i++) { float t = (float)i / n; V q = a * ((1 - t) * (1 - t)) + b * (2 * t * (1 - t)) + c * (t * t); d = min(d, rod(p, last, q, mixf(r1, r2, (float)(i - 1) / n), mixf(r1, r2, t))); last = q; }
  return d;
}
/// The distance to an outline drawn in the plane.
inline float poly(float x, float y, const P* v, int n) {
  float d = 1e9f, s = 1;
  for (int i = 0, j = n - 1; i < n; j = i, i++) {
    P e{v[j].x - v[i].x, v[j].y - v[i].y}, w{x - v[i].x, y - v[i].y};
    float t = clampf((w.x * e.x + w.y * e.y) / max(e.x * e.x + e.y * e.y, 1e-9f)); P b{w.x - e.x * t, w.y - e.y * t};
    d = min(d, b.x * b.x + b.y * b.y);
    bool c1 = y >= v[i].y, c2 = y < v[j].y, c3 = e.x * w.y > e.y * w.x;
    if ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) s = -s;
  }
  return s * std::sqrt(d);
}
typedef std::initializer_list<P> Out;
/// An outline cut in a plate, `t` thick on each side.
inline float plate(V p, Out o, float t, float e = .01f) { float a = poly(p.x, p.y, o.begin(), (int)o.size()) + e, b = std::fabs(p.z) - t + e; return min(max(a, b), 0.f) + len(max(a, 0.f), max(b, 0.f)) - e; }
/// A blade: the plate gets thin near its edge.
inline float blade(V p, Out o, float t, float slope = .35f) { float a = poly(p.x, p.y, o.begin(), (int)o.size()); return max(a, (std::fabs(p.z) - min(t, max(0.f, -a) * slope)) * .92f); }
/// An outline (radius, height) turned around y.
inline float turn(V p, Out o, float e = .008f) { return poly(len(p.x, p.z), p.y, o.begin(), (int)o.size()) - e; }
inline float smin(float a, float b, float k) { float h = clampf(.5f + .5f * (b - a) / k); return mixf(b, a, h) - k * h * (1 - h); }
inline float cut(float a, float b) { return max(a, -b); }
inline float shell(float d, float t) { return std::fabs(d) - t; }

// ---- Materials ----
enum Pattern { NONE, GRAIN, HIDE, HAMMERED, WEAVE, SCALES, ROCK, MARBLE, SCRATCH, FIRE, STRIPES };
struct Mat { V color; float metal, rough; Pattern pattern = NONE; float glow = 0; bool glass = false; };
enum M { STEEL, DARK, GOLD, BRONZE, COPPER, SILVER, RUST, WOOD, DARKWOOD, LEATHER, BLACKLEATHER, BONE, STONE, SLATE, JADE, PAPER, IVORY, SKIN, LEAF, STEM, ROPE, BLACK, WHITE, RED, REDCLOTH, BLUECLOTH, GREENCLOTH, GREYCLOTH, WHITECLOTH, FLAME, GLASS, CLAY, T1, T2, T1METAL, T1GLOW, T1GEM, T1CLOTH, T1GLASS, MATS };
struct Hit { float d; int m; float glow; };
extern thread_local Hit hit;
extern thread_local bool noGlass;
extern thread_local Mat mats[MATS];
/// Adds a shape to the object.
inline void add(float d, int m) {
  if (noGlass && mats[m].glass) return;
  if (d < hit.d) { hit.d = d; hit.m = m; }
  if (mats[m].glow > 0) hit.glow = min(hit.glow, d);
}
typedef void (*Shape)(V);
struct Model { const char* name; Shape shape; float yaw, pitch, roll; uint32_t t1 = 0xB0B4BA, t2 = 0x8A5A32; };
extern const std::vector<Model> MODELS;
