// Draws the models of models.cpp:  render <folder> [size] [name...]
// Each picture is written as raw RGBA (name.rgba, with its size at the top);
// make.py cuts it to the object and saves it as WebP.
#include "engine.h"
#include <atomic>

thread_local Hit hit;
thread_local bool noGlass = false;
thread_local Mat mats[MATS];

static V rgb(uint32_t c) { auto k = [](int v) { return std::pow(v / 255.f, 2.2f); }; return {k(c >> 16 & 255), k(c >> 8 & 255), k(c & 255)}; }

static void materials(const Model& model) {
  auto set = [](int m, uint32_t c, float metal, float rough, Pattern pattern = NONE, float glow = 0, bool glass = false) { mats[m] = {rgb(c), metal, rough, pattern, glow, glass}; };
  set(STEEL, 0xC3C8CF, 1, .28f, SCRATCH); set(DARK, 0x5C6168, 1, .42f, HAMMERED); set(GOLD, 0xE8B04A, 1, .26f); set(BRONZE, 0xB08447, 1, .38f, HAMMERED); set(COPPER, 0xC9744A, 1, .32f);
  set(SILVER, 0xE4E7EC, 1, .2f); set(RUST, 0x8A5A3C, .6f, .7f, ROCK); set(WOOD, 0x9A6536, 0, .6f, GRAIN); set(DARKWOOD, 0x57371F, 0, .55f, GRAIN); set(LEATHER, 0x8A5630, 0, .62f, HIDE);
  set(BLACKLEATHER, 0x3A322E, 0, .5f, HIDE); set(BONE, 0xE3D7B8, 0, .5f, ROCK); set(STONE, 0x8E8C86, 0, .85f, ROCK); set(SLATE, 0x565B63, .1f, .7f, ROCK); set(JADE, 0x56B98C, 0, .16f, MARBLE);
  set(PAPER, 0xE9DDBE, 0, .85f, WEAVE); set(IVORY, 0xF1E8D2, 0, .3f); set(SKIN, 0xE0AC8A, 0, .55f); set(LEAF, 0x4F9A3F, 0, .5f); set(STEM, 0x6B7A35, 0, .6f); set(ROPE, 0xC2A36B, 0, .8f, STRIPES);
  set(BLACK, 0x1E1F23, 0, .3f); set(WHITE, 0xF2F2EF, 0, .4f); set(RED, 0xC22B26, 0, .25f); set(REDCLOTH, 0xA9272B, 0, .8f, WEAVE); set(BLUECLOTH, 0x35548F, 0, .8f, WEAVE); set(GREENCLOTH, 0x47683A, 0, .8f, WEAVE);
  set(GREYCLOTH, 0x77747A, 0, .85f, WEAVE); set(WHITECLOTH, 0xDAD4C6, 0, .85f, WEAVE); set(FLAME, 0xFF8A2A, 0, 1, FIRE, 1); set(GLASS, 0xDDEBF0, 0, .05f, NONE, 0, true); set(CLAY, 0xA86742, 0, .7f, ROCK);
  set(T1, model.t1, 0, .4f); set(T2, model.t2, 0, .5f); set(T1METAL, model.t1, 1, .3f, HAMMERED); set(T1GLOW, model.t1, 0, 1, NONE, 1); set(T1GEM, model.t1, .15f, .06f); set(T1CLOTH, model.t1, 0, .8f, WEAVE); set(T1GLASS, model.t1, 0, .05f, NONE, 0, true);
  // The tone of the picture lifts the colours: they start deeper.
  auto deeper = [](int m, float k) { V& c = mats[m].color; c = {std::pow(c.x, k), std::pow(c.y, k), std::pow(c.z, k)}; };
  deeper(T1GLOW, 1.75f); deeper(T1, 1.25f); deeper(T1GEM, 1.3f); deeper(T2, 1.15f);
}

struct View {
  const Model& model; float cx, cy, half;
  V in(V p) const { return ry(rx(rz(p, -model.roll), -model.pitch), -model.yaw); }
  float field(V p) const { hit = {1e9f, 0, 1e9f}; model.shape(in(p)); return hit.d; }
};

// What the metals see: a dark room, a large light above on the left, a cooler one behind.
static V room(V d, float rough) {
  float soft = .06f + rough * .75f;
  V c = mixv({.045f, .05f, .06f}, {.34f, .37f, .42f}, smooth(-.5f, 1, d.y));
  auto light = [&](V dir, V color, float size) { float k = dot(d, norm(dir)); c = c + color * (smooth(size - soft, size + soft, k) * (1 - rough * .55f)); };
  light({-.55f, .75f, .5f}, {2.6f, 2.5f, 2.35f}, .86f);
  light({.95f, .25f, .25f}, {.75f, .85f, 1.05f}, .9f);
  light({.1f, -.35f, .95f}, {.28f, .27f, .26f}, .8f);
  light({-.2f, .3f, -1}, {.9f, 1, 1.2f}, .75f);
  return c;
}

static void surface(const Mat& mat, V p, V& color, float& bump, float& rough) {
  float n;
  switch (mat.pattern) {
    case GRAIN: n = noise({p.x * 26, p.y * 2.2f, p.z * 26}); color = color * (.72f + .5f * n); bump = n * .006f; break;
    case HIDE: n = fbm(p * 16); color = color * (.78f + .4f * n); bump = n * .012f; break;
    case HAMMERED: n = fbm(p * 7); color = color * (.75f + .45f * n); bump = noise(p * 11) * .011f; rough = clampf(rough + (n - .5f) * .3f, .08f, 1); break;
    case WEAVE: n = .5f + .25f * (std::sin(p.x * 95) + std::sin(p.y * 95 + p.z * 60)); color = color * (.84f + .16f * n + .2f * (fbm(p * 4) - .5f)); break;
    case ROCK: n = fbm(p * 9); color = color * (.62f + .72f * n); bump = n * .03f; break;
    case MARBLE: n = .5f + .5f * std::sin(p.x * 5 + p.y * 3 + fbm(p * 4) * 9); color = color * (.8f + .4f * n); break;
    case SCRATCH: n = noise({p.x * 60, p.y * 3, p.z * 60}); color = color * (.86f + .22f * n); rough = clampf(rough + (n - .5f) * .16f, .05f, 1); break;
    case STRIPES: n = .5f + .5f * std::sin(p.y * 90 + p.x * 55); color = color * (.6f + .5f * n); bump = n * .01f; break;
    default: break;
  }
}

static V fire(float y) { return y < .5f ? mixv({3.2f, 2.3f, .75f}, {2.8f, 1.05f, .16f}, clampf(y * 2)) : mixv({2.8f, 1.05f, .16f}, {1.5f, .16f, .04f}, clampf(y * 2 - 1)); }

struct Pixel { V color{0, 0, 0}; float alpha = 0; };

static Pixel trace(const View& view, float x, float y) {
  Pixel out;
  V from{x, y, 4}, dir{0, 0, -1};
  float left = 1; V sum{0, 0, 0};
  noGlass = false;
  float start = 0;
  for (int layer = 0; layer < 2; layer++) {
    float t = start, near = 1e9f; int nearest = 0; bool found = false;
    for (int i = 0; i < 260 && t < 8; i++) {
      V p = from + dir * t;
      float d = view.field(p);
      if (hit.glow < near) { near = hit.glow; nearest = hit.m; }
      if (d < .0012f) { found = true; break; }
      t += max(d * .62f, .0015f);
    }
    V p = from + dir * t;
    if (!found) {
      if (near < .6f) { // the light around something that glows
        float k = std::exp(-near * 9) * .55f;
        V c = mats[nearest].glow > 0 ? mats[nearest].color : V{1, .6f, .3f};
        out.color = sum + c * (k * left * 1.6f); out.alpha = 1 - left * (1 - k);
        noGlass = false;
        return out;
      }
      out.color = sum; out.alpha = 1 - left; noGlass = false; return out;
    }
    Mat mat = mats[hit.m];
    auto normal = [&](V q, float e) { return norm({view.field(q + V{e, 0, 0}) - view.field(q - V{e, 0, 0}), view.field(q + V{0, e, 0}) - view.field(q - V{0, e, 0}), view.field(q + V{0, 0, e}) - view.field(q - V{0, 0, e})}); };
    V n = normal(p, .004f), color = mat.color, q = view.in(p);
    float bump = 0, rough = mat.rough;
    surface(mat, q, color, bump, rough);
    if (mat.pattern == ROCK || mat.pattern == HIDE || mat.pattern == HAMMERED || mat.pattern == STRIPES) {
      auto high = [&](V r) { V c = color; float b = 0, k = 0; surface(mat, view.in(r), c, b, k); return b; };
      float e = .006f, h = high(p);
      V g{high(p + V{e, 0, 0}) - h, high(p + V{0, e, 0}) - h, high(p + V{0, 0, e}) - h};
      n = norm(n - (g - n * dot(g, n)) * (.55f / e));
    }
    float face = clampf(-dot(n, dir)), fresnel = std::pow(1 - face, 5.f);
    V bounce = dir - n * (2 * dot(dir, n));
    if (mat.glass) {
      float k = .1f + .55f * std::pow(1 - face, 2.f);
      sum = sum + (color * k * .8f + room(bounce, .02f) * (.12f + .7f * fresnel)) * left;
      left *= 1 - k; noGlass = true; start = t + .004f;
      continue;
    }
    if (mat.glow > 0) {
      V c = mat.pattern == FIRE ? fire(clampf(q.y * .55f + .45f + (1 - face) * .55f)) : mixv(color * 1.35f, V{1.5f, 1.5f, 1.5f}, std::pow(face, 4.f) * .5f);
      out.color = sum + c * left; out.alpha = 1; noGlass = false; return out;
    }
    V sun = norm({-.55f, .75f, .62f});
    float shade = 1;
    for (float s = .03f; s < 1.6f;) { float d = view.field(p + n * .01f + sun * s); if (d < .001f) { shade = 0; break; } shade = min(shade, 9 * d / s); s += clampf(d, .02f, .2f); }
    float hollow = 1;
    for (int i = 1; i <= 4; i++) { float r = .045f * i * i * .55f; hollow -= (r - view.field(p + n * r)) * (1.5f / i); }
    hollow = clampf(hollow, .12f, 1);
    float lit = clampf(dot(n, sun)) * mixf(.12f, 1, smooth(0, 1, shade));
    V sky = mixv({.17f, .16f, .16f}, {.52f, .56f, .63f}, .5f + .5f * n.y);
    float rim = std::pow(1 - face, 2.5f) * clampf(.4f + n.x * .6f + n.y * .3f) * .5f;
    V diffuse = color * (V{2.25f, 2.12f, 1.95f} * lit + sky * hollow + V{.7f, .8f, 1} * rim);
    V half = norm(sun - dir);
    float power = 2 / max(rough * rough * rough, .0006f), shine = std::pow(clampf(dot(n, half)), power) * min((power + 8) / 26, 9.f) * smooth(0, 1, shade);
    V look = room(bounce, rough) * mixf(.35f, 1, hollow);
    V plain = diffuse + look * (.04f + .5f * fresnel) * (1 - rough * .7f) + V{1, .97f, .9f} * (shine * .1f * (1 - rough));
    V metal = color * (look * 1.35f + V{1.6f, 1.5f, 1.4f} * (lit * .42f) + V{1, 1, 1} * (shine * .3f)) + look * (fresnel * .4f);
    out.color = sum + mixv(plain, metal, mat.metal) * left;
    out.alpha = 1;
    noGlass = false;
    return out;
  }
  out.color = sum; out.alpha = 1 - left; noGlass = false;
  return out;
}

static uint8_t tone(float x) { x = max(x, 0.f) * .92f; x = x * (2.51f * x + .03f) / (x * (2.43f * x + .59f) + .14f); return (uint8_t)(std::pow(clampf(x), 1 / 2.2f) * 255 + .5f); }

int main(int count, char** words) {
  std::string folder = words[1]; int size = count > 2 ? atoi(words[2]) : 512;
  std::vector<const Model*> wanted;
  for (auto& model : MODELS) { bool take = count <= 3; for (int i = 3; i < count; i++) take |= !strcmp(words[i], model.name); if (take) wanted.push_back(&model); }
  std::atomic<size_t> next{0};
  auto work = [&] {
    for (size_t at; (at = next++) < wanted.size();) {
      const Model& model = *wanted[at]; materials(model);
      View view{model, 0, 0, 2.6f};
      // Where the object is, then the drawing at that size.
      const int rough = 130; float x0 = 9, x1 = -9, y0 = 9, y1 = -9;
      for (int j = 0; j < rough; j++) for (int i = 0; i < rough; i++) {
        float x = ((i + .5f) / rough * 2 - 1) * view.half, y = (1 - (j + .5f) / rough * 2) * view.half;
        if (trace(view, x, y).alpha > .04f) { x0 = min(x0, x); x1 = max(x1, x); y0 = min(y0, y); y1 = max(y1, y); }
      }
      if (x1 < x0) { fprintf(stderr, "%s is empty\n", model.name); continue; }
      view.cx = (x0 + x1) / 2; view.cy = (y0 + y1) / 2; view.half = max(x1 - x0, y1 - y0) / 2 + .06f;
      std::vector<uint8_t> image(size * size * 4);
      for (int j = 0; j < size; j++) for (int i = 0; i < size; i++) {
        Pixel p = trace(view, view.cx + ((i + .5f) / size * 2 - 1) * view.half, view.cy + (1 - (j + .5f) / size * 2) * view.half);
        uint8_t* o = &image[(j * size + i) * 4]; float a = max(p.alpha, 1e-4f);
        o[0] = tone(p.color.x / a); o[1] = tone(p.color.y / a); o[2] = tone(p.color.z / a); o[3] = (uint8_t)(clampf(p.alpha) * 255 + .5f);
      }
      FILE* file = fopen((folder + "/" + model.name + ".rgba").c_str(), "wb"); fwrite(&size, 4, 1, file); fwrite(image.data(), 1, image.size(), file); fclose(file);
    }
  };
  std::vector<std::thread> threads; for (unsigned i = 0; i < max(1u, std::thread::hardware_concurrency()); i++) threads.emplace_back(work);
  for (auto& thread : threads) thread.join();
}
