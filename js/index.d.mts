import type {ArcClass, GlyphClass, MapLanguage} from "./vocabulary.mjs";
export * from "./vocabulary.mjs";

type MapObject = SbgnMap | Glyph | Arc | Port;
export function getById(root: Document | MapObject | ArcGroup, id: string): MapObject | undefined;

export class SbgnError extends Error {}

export interface Issue {
  severity: "error" | "warning";
  code: string;
  message: string;
  element_id: string | null;
  line: number;
  column: number;
}

interface Annotated {
  notes?: string[];
  extensions?: string[];
}
export interface Point extends Annotated { x: number; y: number }
export interface BoundingBox extends Point { width: number; height: number }
export interface Label extends Annotated { text: string; bbox?: BoundingBox }
export interface Port extends Point { id: string }
export interface Glyph extends Annotated {
  id: string;
  kind: string;
  bbox: BoundingBox;
  orientation?: string;
  compartment_ref?: string;
  compartment_order?: number;
  map_ref?: string;
  tag_ref?: string;
  label?: Label;
  state?: { value?: string; variable?: string };
  clone_marker?: { label?: Label };
  callout?: { point: Point; target?: string };
  entity?: { name: string };
  glyphs?: Glyph[];
  ports?: Port[];
}
export interface Waypoint { x: number; y: number; control_points?: Point[] }
export interface Arc extends Annotated {
  id: string;
  kind: string;
  source: string;
  target: string;
  start: { x: number; y: number };
  end: Waypoint;
  waypoints?: Waypoint[];
  glyphs?: Glyph[];
  ports?: Port[];
}
export interface ArcGroup extends Annotated { kind: string; glyphs?: Glyph[]; arcs?: Arc[] }
export interface SbgnMap extends Annotated {
  id: string;
  language?: string;
  version?: string;
  bbox?: BoundingBox;
  glyphs?: Glyph[];
  arcs?: Arc[];
  arc_groups?: ArcGroup[];
}
export interface Document extends Annotated { maps: SbgnMap[] }

export interface Graphics {
  stroke?: string;
  stroke_width?: number;
  fill?: string;
  fill_rule?: string;
  font_family?: string;
  font_weight?: string;
  font_style?: string;
  text_anchor?: string;
  vertical_text_anchor?: string;
  font_size?: number;
}
export interface RenderInformation {
  id?: string;
  name?: string;
  program_name?: string;
  program_version?: string;
  background_color?: string;
  colors: {id: string; value: string}[];
  gradients: {
    id: string;
    x1?: string; x2?: string; y1?: string; y2?: string;
    stops?: {offset: string; color: string}[];
  }[];
  styles: {ids?: string; roles?: string; types?: string; graphics: Graphics}[];
}

export interface Catalogue {
  versions: Record<string, {
    language: string; level: number; version: string; name: string;
    year: number | null; doi: string | null;
  }>;
  languages: Record<string, {
    latest: string; abbreviation: string; glyphs: string[]; arcs: string[]; deprecated: string[];
  }>;
}

type Language = MapLanguage | "PD" | "AF" | "ER" | (string & {});

export interface BuilderGlyph extends MapBuilder {
  readonly type: "glyph";
  id: string;
  kind: GlyphClass | (string & {});
  label?: string;
  x: number;
  y: number;
  width?: number;
  height?: number;
}

export interface BuilderArc extends MapBuilder {
  readonly type: "connect";
  id?: string;
  kind: ArcClass | (string & {});
  source: string | BuilderGlyph;
  target: string | BuilderGlyph;
}

export interface MapBuilder {
  glyph(id: string, kind: GlyphClass | (string & {}), options: {
    x: number; y: number; label?: string; width?: number; height?: number;
  }): BuilderGlyph;
  process(id: string, center: {x: number; y: number}): BuilderGlyph;
  connect(source: string | BuilderGlyph, target: string | BuilderGlyph,
          kind: ArcClass | (string & {}), id?: string): BuilderArc;
  getById(id: string): BuilderGlyph | BuilderArc | undefined;
  build(): Document;
}

export interface DrawStyle {
  fill?: string;
  stroke?: string;
  stroke_width?: number;
  font_size?: number;
  font_color?: string;
  font_family?: string;
  font_style?: string;
  font_weight?: string;
  opacity?: number;
  dash?: string;
  fill_rule?: "evenodd" | "nonzero";
  text_anchor?: "start" | "middle" | "end";
  vertical_text_anchor?: "top" | "middle" | "bottom" | "baseline";
}

export interface RenderOptions {
  mapId?: string;
  theme?: "default" | "light" | "dark" | "colorful" | "publication";
  width?: number;
  scale?: number;
  padding?: number;
  background?: string;
  styles?: Record<string, DrawStyle>;
}

export interface LibSbgn {
  renderSvg(document: Document, options?: RenderOptions): string;
  renderPng(document: Document, options?: RenderOptions): Uint8Array;
  renderBytes(json: string): Uint8Array;
  getById: typeof getById;
  mapBuilder(id: string, language?: Language): MapBuilder;
  request(json: string): string;
  run(request: {op: string; xml?: string; document?: object}): unknown;
  newDocument(id: string, language: Language): Document;
  mapLanguage(map: SbgnMap): string | null;
  renderFromExtension(extensions: string[]): RenderInformation | null;
  read(xml: string): Document;
  write(document: Document): string;
  validate(xml: string): Issue[];
  validateSchema(xml: string): Issue[];
  validateSchematron(xml: string): Issue[];
  validateRender(xml: string): Issue[];
  check(xml: string): Issue[];
  specifications(): Catalogue;
  upconvert(xml: string): string;
  readRender(xml: string): RenderInformation;
  writeRender(document: RenderInformation): string;
}

export function createLibSbgn(source?: WebAssembly.Module | BufferSource | URL | string): Promise<LibSbgn>;
