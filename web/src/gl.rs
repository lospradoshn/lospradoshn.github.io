//! Capa delgada sobre WebGL2: programas, mallas, texturas y lienzos.

use js_sys::{Float32Array, Uint8Array};
use std::cell::RefCell;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;
use web_sys::{
    WebGl2RenderingContext, WebGlBuffer, WebGlFramebuffer, WebGlProgram, WebGlRenderbuffer, WebGlShader, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject,
};

pub type Gl = WebGl2RenderingContext;

/// Unidad fija de cada textura: se asigna una vez por programa y no se vuelve a tocar.
pub const UNIDADES: [(&str, i32); 13] = [
    ("uRuido", 0),
    ("uMapaA", 1),
    ("uMapaB", 2),
    ("uSombra", 3),
    ("uHojas", 4),
    ("uRotulo", 5),
    ("uImg", 6),
    ("uBorroso", 7),
    ("uBrillo", 8),
    ("uAlturas", 9),
    ("uOtra", 10),
    ("uLetreros", 11),
    ("uAviso", 12),
];

pub fn bytes<T: Copy>(v: &[T]) -> &[u8] {
    // Solo se usa con estructuras `repr(C)` sin relleno (Vert, Hoja, Hilo, f32).
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

pub struct Programa {
    pub p: WebGlProgram,
    partes: [WebGlShader; 2],
    nombre: &'static str,
    lugares: RefCell<HashMap<&'static str, Option<WebGlUniformLocation>>>,
}

fn sombreador(gl: &Gl, tipo: u32, partes: &[&str]) -> WebGlShader {
    let s = gl.create_shader(tipo).unwrap_throw();
    gl.shader_source(&s, &partes.concat());
    gl.compile_shader(&s);
    s
}

impl Programa {
    /// Compila y enlaza sin esperar el resultado, para que el navegador trabaje en paralelo.
    pub fn new(gl: &Gl, nombre: &'static str, vs: &[&str], fs: &[&str]) -> Programa {
        let partes = [sombreador(gl, Gl::VERTEX_SHADER, vs), sombreador(gl, Gl::FRAGMENT_SHADER, fs)];
        let p = gl.create_program().unwrap_throw();
        for s in &partes {
            gl.attach_shader(&p, s);
        }
        gl.link_program(&p);
        Programa { p, partes, nombre, lugares: Default::default() }
    }

    /// ¿Ya terminó de compilar? Solo se sabe si el navegador lo avisa; si no, se responde que sí.
    pub fn lista(&self, gl: &Gl, avisa: bool) -> bool {
        const COMPLETION_STATUS: u32 = 0x91B1;
        !avisa || gl.get_program_parameter(&self.p, COMPLETION_STATUS).as_bool().unwrap_or(true)
    }

    /// Revisa el enlace y deja listas las texturas y el bloque común.
    pub fn revisa(&self, gl: &Gl) -> Result<(), String> {
        if !gl.get_program_parameter(&self.p, Gl::LINK_STATUS).as_bool().unwrap_or(false) {
            let mut e = format!("{}: {}", self.nombre, gl.get_program_info_log(&self.p).unwrap_or_default());
            for s in &self.partes {
                e += &gl.get_shader_info_log(s).unwrap_or_default();
            }
            return Err(e);
        }
        gl.use_program(Some(&self.p));
        for (n, u) in UNIDADES {
            if let Some(l) = gl.get_uniform_location(&self.p, n) {
                gl.uniform1i(Some(&l), u);
            }
        }
        for (i, n) in ["Cuadro", "Plano"].into_iter().enumerate() {
            let b = gl.get_uniform_block_index(&self.p, n);
            if b != Gl::INVALID_INDEX {
                gl.uniform_block_binding(&self.p, b, i as u32);
            }
        }
        Ok(())
    }

    fn lugar(&self, gl: &Gl, n: &'static str) -> Option<WebGlUniformLocation> {
        self.lugares.borrow_mut().entry(n).or_insert_with(|| gl.get_uniform_location(&self.p, n)).clone()
    }
    pub fn usa(&self, gl: &Gl) {
        gl.use_program(Some(&self.p));
    }
    pub fn m4(&self, gl: &Gl, n: &'static str, m: &[f32; 16]) {
        gl.uniform_matrix4fv_with_f32_array(self.lugar(gl, n).as_ref(), false, m);
    }
    pub fn v4(&self, gl: &Gl, n: &'static str, v: [f32; 4]) {
        gl.uniform4f(self.lugar(gl, n).as_ref(), v[0], v[1], v[2], v[3]);
    }
    pub fn v2(&self, gl: &Gl, n: &'static str, v: [f32; 2]) {
        gl.uniform2f(self.lugar(gl, n).as_ref(), v[0], v[1]);
    }
    pub fn f(&self, gl: &Gl, n: &'static str, v: f32) {
        gl.uniform1f(self.lugar(gl, n).as_ref(), v);
    }
}

pub fn bufer<T: Copy>(gl: &Gl, destino: u32, v: &[T], uso: u32) -> WebGlBuffer {
    let b = gl.create_buffer().unwrap_throw();
    gl.bind_buffer(destino, Some(&b));
    unsafe { gl.buffer_data_with_array_buffer_view(destino, &Uint8Array::view(bytes(v)), uso) };
    b
}

/// Algo que se dibuja: su geometría, sus copias y la esfera que la contiene.
pub struct Dibujo {
    pub vao: WebGlVertexArrayObject,
    pub indices: i32,
    pub copias: i32,
    pub bufer_copias: WebGlBuffer,
    pub centro: mundo::mates::V3,
    pub radio: f32,
}

/// Una copia: tres filas de la matriz y el tinte (w = momento en que brota).
pub type Copia16 = [f32; 16];

pub fn copia(m: &mundo::mates::M4, tinte: [f32; 3], orden: f32) -> Copia16 {
    let a = &m.0;
    [a[0], a[4], a[8], a[12], a[1], a[5], a[9], a[13], a[2], a[6], a[10], a[14], tinte[0], tinte[1], tinte[2], orden]
}

/// Apunta los atributos de copia al búfer activo, empezando en la copia `desde`.
fn atributos_copia(gl: &Gl, desde: i32) {
    for k in 0..4 {
        gl.enable_vertex_attrib_array(5 + k);
        gl.vertex_attrib_pointer_with_i32(5 + k, 4, Gl::FLOAT, false, 64, desde * 64 + k as i32 * 16);
        gl.vertex_attrib_divisor(5 + k, 1);
    }
}

fn atributos_vert(gl: &Gl) {
    for i in 0..5 {
        gl.enable_vertex_attrib_array(i);
    }
    gl.vertex_attrib_pointer_with_i32(0, 3, Gl::FLOAT, false, 32, 0);
    gl.vertex_attrib_pointer_with_i32(1, 4, Gl::BYTE, true, 32, 12);
    gl.vertex_attrib_pointer_with_i32(2, 4, Gl::UNSIGNED_BYTE, true, 32, 16);
    gl.vertex_attrib_pointer_with_i32(3, 2, Gl::FLOAT, false, 32, 20);
    gl.vertex_attrib_i_pointer_with_i32(4, 4, Gl::UNSIGNED_BYTE, 32, 28);
}

/// Geometría de una planta: cuántos índices se dibujan según la distancia.
pub struct Capa {
    vao: WebGlVertexArrayObject,
    pub cortes: [i32; 3],
    pub total: f32,
}

impl Capa {
    pub fn malla(gl: &Gl, m: &mundo::malla::Malla, cortes: [usize; 3]) -> Capa {
        let vao = gl.create_vertex_array().unwrap_throw();
        gl.bind_vertex_array(Some(&vao));
        bufer(gl, Gl::ARRAY_BUFFER, &m.v, Gl::STATIC_DRAW);
        atributos_vert(gl);
        bufer(gl, Gl::ELEMENT_ARRAY_BUFFER, &m.i, Gl::STATIC_DRAW);
        gl.bind_vertex_array(None);
        Capa { vao, cortes: cortes.map(|c| c as i32), total: 1.0 }
    }
    pub fn hojas(gl: &Gl, h: &[mundo::arboles::Hoja]) -> Capa {
        let vao = gl.create_vertex_array().unwrap_throw();
        gl.bind_vertex_array(Some(&vao));
        let v: Vec<mundo::arboles::Hoja> = h.iter().flat_map(|x| [*x; 4]).collect();
        bufer(gl, Gl::ARRAY_BUFFER, &v, Gl::STATIC_DRAW);
        for i in 0..3 {
            gl.enable_vertex_attrib_array(i);
        }
        gl.vertex_attrib_pointer_with_i32(0, 4, Gl::FLOAT, false, 24, 0);
        gl.vertex_attrib_pointer_with_i32(1, 4, Gl::BYTE, true, 24, 16);
        gl.vertex_attrib_i_pointer_with_i32(2, 4, Gl::UNSIGNED_BYTE, 24, 20);
        let i: Vec<u32> = (0..h.len() as u32).flat_map(|k| [k * 4, k * 4 + 1, k * 4 + 2, k * 4, k * 4 + 2, k * 4 + 3]).collect();
        bufer(gl, Gl::ELEMENT_ARRAY_BUFFER, &i, Gl::STATIC_DRAW);
        gl.bind_vertex_array(None);
        let n = h.len();
        Capa { vao, cortes: [n, n.div_ceil(2), n.div_ceil(5)].map(|c| c as i32 * 6), total: n as f32 }
    }
    /// Dibuja `n` copias que empiezan en `desde` dentro del búfer.
    pub fn pinta(&self, gl: &Gl, copias: &WebGlBuffer, nivel: usize, desde: i32, n: i32) {
        gl.bind_vertex_array(Some(&self.vao));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(copias));
        atributos_copia(gl, desde);
        gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, self.cortes[nivel], Gl::UNSIGNED_INT, 0, n);
    }
}

pub fn sube_copias(gl: &Gl, b: &WebGlBuffer, v: &[Copia16]) {
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(b));
    unsafe { gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &Uint8Array::view(bytes(v)), Gl::STREAM_DRAW) };
}

pub fn sube_malla(gl: &Gl, m: &mundo::malla::Malla, copias: &[Copia16]) -> Dibujo {
    let vao = gl.create_vertex_array().unwrap_throw();
    gl.bind_vertex_array(Some(&vao));
    bufer(gl, Gl::ARRAY_BUFFER, &m.v, Gl::STATIC_DRAW);
    atributos_vert(gl);
    let base = [copia(&mundo::mates::M4::ID, [1.0; 3], 0.0)];
    let c = if copias.is_empty() { &base[..] } else { copias };
    let bufer_copias = bufer(gl, Gl::ARRAY_BUFFER, c, if copias.is_empty() { Gl::STATIC_DRAW } else { Gl::DYNAMIC_DRAW });
    atributos_copia(gl, 0);
    bufer(gl, Gl::ELEMENT_ARRAY_BUFFER, &m.i, Gl::STATIC_DRAW);
    gl.bind_vertex_array(None);
    let (centro, radio) = if copias.is_empty() { m.esfera_limite() } else { (mundo::mates::V3::CERO, 1e9) };
    Dibujo { vao, indices: m.i.len() as i32, copias: c.len() as i32, bufer_copias, centro, radio }
}

impl Dibujo {
    pub fn pinta(&self, gl: &Gl) {
        gl.bind_vertex_array(Some(&self.vao));
        gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, self.indices, Gl::UNSIGNED_INT, 0, self.copias);
    }
    pub fn pinta_n(&self, gl: &Gl, n: i32) {
        gl.bind_vertex_array(Some(&self.vao));
        gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, self.indices, Gl::UNSIGNED_INT, 0, n.min(self.copias));
    }
    pub fn mueve(&self, gl: &Gl, copias: &[Copia16]) {
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.bufer_copias));
        unsafe { gl.buffer_sub_data_with_i32_and_array_buffer_view(Gl::ARRAY_BUFFER, 0, &Uint8Array::view(bytes(copias))) };
    }
}

/// Líneas delgadas: cada una es una copia de un cuadro que arma el sombreador.
pub struct Hilos {
    vao: WebGlVertexArrayObject,
    n: i32,
}

impl Hilos {
    pub fn new(gl: &Gl, h: &[mundo::lindero::Hilo]) -> Hilos {
        let vao = gl.create_vertex_array().unwrap_throw();
        gl.bind_vertex_array(Some(&vao));
        bufer(gl, Gl::ARRAY_BUFFER, h, Gl::STATIC_DRAW);
        for i in 0..2 {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_pointer_with_i32(i, 4, Gl::FLOAT, false, 32, i as i32 * 16);
            gl.vertex_attrib_divisor(i, 1);
        }
        gl.bind_vertex_array(None);
        Hilos { vao, n: h.len() as i32 }
    }
    pub fn pinta(&self, gl: &Gl) {
        gl.bind_vertex_array(Some(&self.vao));
        gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, self.n);
    }
}

/// Bloque de datos que comparten los sombreadores.
pub struct Bloque {
    b: WebGlBuffer,
}
impl Bloque {
    /// `punto` es el enlace: 0 para lo del cuadro, 1 para el plano.
    pub fn new(gl: &Gl, floats: usize, punto: u32) -> Bloque {
        let b = gl.create_buffer().unwrap_throw();
        gl.bind_buffer(Gl::UNIFORM_BUFFER, Some(&b));
        gl.buffer_data_with_i32(Gl::UNIFORM_BUFFER, floats as i32 * 4, Gl::DYNAMIC_DRAW);
        gl.bind_buffer_base(Gl::UNIFORM_BUFFER, punto, Some(&b));
        Bloque { b }
    }
    pub fn pon(&self, gl: &Gl, v: &[f32]) {
        gl.bind_buffer(Gl::UNIFORM_BUFFER, Some(&self.b));
        unsafe { gl.buffer_sub_data_with_i32_and_array_buffer_view(Gl::UNIFORM_BUFFER, 0, &Float32Array::view(v)) };
    }
}

pub fn ajusta(gl: &Gl, destino: u32, filtro_min: u32, filtro_mag: u32, borde: u32) {
    gl.tex_parameteri(destino, Gl::TEXTURE_MIN_FILTER, filtro_min as i32);
    gl.tex_parameteri(destino, Gl::TEXTURE_MAG_FILTER, filtro_mag as i32);
    gl.tex_parameteri(destino, Gl::TEXTURE_WRAP_S, borde as i32);
    gl.tex_parameteri(destino, Gl::TEXTURE_WRAP_T, borde as i32);
}

pub fn textura_8(gl: &Gl, unidad: u32, w: i32, h: i32, interno: u32, formato: u32, datos: &[u8], borde: u32, anis: f32) -> WebGlTexture {
    let t = gl.create_texture().unwrap_throw();
    gl.active_texture(Gl::TEXTURE0 + unidad);
    gl.bind_texture(Gl::TEXTURE_2D, Some(&t));
    gl.pixel_storei(Gl::UNPACK_ALIGNMENT, 1);
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(Gl::TEXTURE_2D, 0, interno as i32, w, h, 0, formato, Gl::UNSIGNED_BYTE, Some(datos))
        .unwrap_throw();
    gl.generate_mipmap(Gl::TEXTURE_2D);
    ajusta(gl, Gl::TEXTURE_2D, Gl::LINEAR_MIPMAP_LINEAR, Gl::LINEAR, borde);
    if anis > 1.0 {
        gl.tex_parameterf(Gl::TEXTURE_2D, 0x84FE, anis);
    }
    t
}

/// Textura de media precisión donde se puede dibujar.
pub fn textura_16(gl: &Gl, unidad: u32, w: i32, h: i32, canal: (u32, u32)) -> WebGlTexture {
    let t = gl.create_texture().unwrap_throw();
    gl.active_texture(Gl::TEXTURE0 + unidad);
    gl.bind_texture(Gl::TEXTURE_2D, Some(&t));
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(Gl::TEXTURE_2D, 0, canal.0 as i32, w, h, 0, canal.1, Gl::HALF_FLOAT, None)
        .unwrap_throw();
    ajusta(gl, Gl::TEXTURE_2D, Gl::LINEAR, Gl::LINEAR, Gl::CLAMP_TO_EDGE);
    t
}

/// Imagen intermedia: textura con su lienzo.
pub struct Lienzo {
    pub fbo: WebGlFramebuffer,
    pub tex: WebGlTexture,
    pub w: i32,
    pub h: i32,
}
impl Lienzo {
    pub fn new(gl: &Gl, w: i32, h: i32) -> Lienzo {
        let (w, h) = (w.max(1), h.max(1));
        let tex = textura_16(gl, 15, w, h, (Gl::RGBA16F, Gl::RGBA));
        let fbo = gl.create_framebuffer().unwrap_throw();
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&fbo));
        gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, Gl::COLOR_ATTACHMENT0, Gl::TEXTURE_2D, Some(&tex), 0);
        Lienzo { fbo, tex, w, h }
    }
    pub fn dibuja(&self, gl: &Gl) {
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.fbo));
        gl.viewport(0, 0, self.w, self.h);
    }
    pub fn lee(&self, gl: &Gl, unidad: u32) {
        gl.active_texture(Gl::TEXTURE0 + unidad);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.tex));
    }
    pub fn borra(self, gl: &Gl) {
        gl.delete_texture(Some(&self.tex));
        gl.delete_framebuffer(Some(&self.fbo));
    }
}

/// Lienzo principal con varias muestras por punto y profundidad.
pub struct Muestras {
    pub fbo: WebGlFramebuffer,
    rb: [WebGlRenderbuffer; 2],
}
impl Muestras {
    pub fn new(gl: &Gl, w: i32, h: i32, n: i32) -> Muestras {
        let fbo = gl.create_framebuffer().unwrap_throw();
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&fbo));
        let hace = |formato: u32, punto: u32| {
            let rb = gl.create_renderbuffer().unwrap_throw();
            gl.bind_renderbuffer(Gl::RENDERBUFFER, Some(&rb));
            gl.renderbuffer_storage_multisample(Gl::RENDERBUFFER, n, formato, w, h);
            gl.framebuffer_renderbuffer(Gl::FRAMEBUFFER, punto, Gl::RENDERBUFFER, Some(&rb));
            rb
        };
        let rb = [hace(Gl::RGBA16F, Gl::COLOR_ATTACHMENT0), hace(Gl::DEPTH_COMPONENT24, Gl::DEPTH_ATTACHMENT)];
        Muestras { fbo, rb }
    }
    pub fn borra(self, gl: &Gl) {
        for r in &self.rb {
            gl.delete_renderbuffer(Some(r));
        }
        gl.delete_framebuffer(Some(&self.fbo));
    }
}
