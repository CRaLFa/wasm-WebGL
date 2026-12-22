pub extern crate nalgebra_glm as glm;

use std::{
    cell::RefCell,
    collections::HashMap,
    f32::consts,
    rc::Rc,
};
use wasm_bindgen::{
    prelude::*,
    JsCast,
};
use web_sys::{
    WebGl2RenderingContext as GL,
    *,
};

pub type UniformLocationMap = HashMap<String, WebGlUniformLocation>;

pub fn init_gl() -> Result<GL, JsValue> {
    console_error_panic_hook::set_once();

    let document = web_sys::window().unwrap()
        .document().unwrap();
    let canvas = document.get_element_by_id("canvas")
        .ok_or("canvas not found")?
        .dyn_into::<HtmlCanvasElement>()?;
    canvas.set_width(768);
    canvas.set_height(768);

    let gl = canvas.get_context("webgl2")?
        .ok_or("Failed to get WebGl2RenderingContext")?
        .dyn_into::<GL>()?;

    gl.enable(GL::DEPTH_TEST);
    gl.depth_func(GL::LEQUAL);
    gl.enable(GL::CULL_FACE);

    Ok(gl)
}

pub fn create_program(gl: &GL, vertex_source: &str, fragment_source: &str) -> Result<WebGlProgram, String> {
    let vertex_shader = create_shader(gl, GL::VERTEX_SHADER, vertex_source)?;
    let fragment_shader = create_shader(gl, GL::FRAGMENT_SHADER, fragment_source)?;

    let program = gl.create_program().ok_or("Failed to create program object")?;
    gl.attach_shader(&program, &vertex_shader);
    gl.attach_shader(&program, &fragment_shader);
    gl.link_program(&program);

    if gl.get_program_parameter(&program, GL::LINK_STATUS).as_bool().unwrap_or(false) {
        Ok(program)
    } else {
        let log = gl.get_program_info_log(&program).unwrap_or(String::from("Failed to link program"));
        gl.delete_program(Some(&program));
        Err(log)
    }
}

fn create_shader(gl: &GL, shader_type: u32, source: &str) -> Result<WebGlShader, String> {
    let shader = gl.create_shader(shader_type).ok_or("Failed to create shader object")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);

    if gl.get_shader_parameter(&shader, GL::COMPILE_STATUS).as_bool().unwrap_or(false) {
        Ok(shader)
    } else {
        let log = gl.get_shader_info_log(&shader).unwrap_or(String::from("Failed to compile shader"));
        gl.delete_shader(Some(&shader));
        Err(log)
    }
}

pub fn get_vertices() -> Vec<f32> {
    vec![
        // 前面
        -0.5, -0.5,  0.5,
         0.5, -0.5,  0.5,
         0.5,  0.5,  0.5,
        -0.5,  0.5,  0.5,
        // 背面
        -0.5, -0.5, -0.5,
        -0.5,  0.5, -0.5,
         0.5,  0.5, -0.5,
         0.5, -0.5, -0.5,
        // 上面
        -0.5,  0.5, -0.5,
        -0.5,  0.5,  0.5,
         0.5,  0.5,  0.5,
         0.5,  0.5, -0.5,
        // 下面
        -0.5, -0.5, -0.5,
         0.5, -0.5, -0.5,
         0.5, -0.5,  0.5,
        -0.5, -0.5,  0.5,
        // 右面
         0.5, -0.5, -0.5,
         0.5,  0.5, -0.5,
         0.5,  0.5,  0.5,
         0.5, -0.5,  0.5,
        // 左面
        -0.5, -0.5, -0.5,
        -0.5, -0.5,  0.5,
        -0.5,  0.5,  0.5,
        -0.5,  0.5, -0.5,
    ]
}

pub fn get_colors() -> Vec<f32> {
    [
        1.0, 0.0, 0.0, 1.0,
        0.0, 1.0, 0.0, 1.0,
        0.0, 0.0, 1.0, 1.0,
        1.0, 1.0, 0.0, 1.0,
    ].repeat(6)
}

pub fn get_normals() -> Vec<f32> {
    let surface_normals = [
        [ 0.0,  0.0,  1.0 ],
        [ 0.0,  0.0, -1.0 ],
        [ 0.0,  1.0,  0.0 ],
        [ 0.0, -1.0,  0.0 ],
        [ 1.0,  0.0,  0.0 ],
        [-1.0,  0.0,  0.0 ],
    ];
    surface_normals.iter()
        .flat_map(|n| n.repeat(4))
        .collect::<Vec<_>>()
}

pub fn get_indices() -> Vec<u16> {
    let vertex_indices = [
        0, 1, 2,
        0, 2, 3,
    ];
    [vertex_indices; 6].iter().enumerate()
        .flat_map(|(i, v)| v.iter().map(move |u| u + 4 * i as u16))
        .collect::<Vec<_>>()
}

pub fn create_vao(
    gl: &GL,
    vbo_data: &[&[f32]],
    locations: &[u32],
    ibo_data: &[u16],
    vertex_count: i32,
) -> Result<WebGlVertexArrayObject, String> {
    let vao = gl.create_vertex_array().ok_or("Failed to create vertex array object")?;
    gl.bind_vertex_array(Some(&vao));

    for i in 0..vbo_data.len() {
        let vbo = gl.create_buffer().ok_or("Failed to create buffer")?;
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&vbo));
        unsafe {
            let view = js_sys::Float32Array::view(vbo_data[i]);
            gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &view, GL::STATIC_DRAW);
        }
        gl.enable_vertex_attrib_array(locations[i]);
        let size = vbo_data[i].len() as i32 / vertex_count;
        gl.vertex_attrib_pointer_with_i32(locations[i], size, GL::FLOAT, false, 0, 0);
    }

    let ibo = gl.create_buffer().ok_or("Failed to create buffer")?;
    gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, Some(&ibo));
    unsafe {
        let view = js_sys::Uint16Array::view(ibo_data);
        gl.buffer_data_with_array_buffer_view(GL::ELEMENT_ARRAY_BUFFER, &view, GL::STATIC_DRAW);
    }

    gl.bind_vertex_array(None);

    Ok(vao)
}

pub fn get_uniform_location_map(gl: &GL, program: &WebGlProgram, uniforms: &[&str]) -> UniformLocationMap {
    uniforms.iter()
        .map(|&u| (String::from(u), gl.get_uniform_location(program, u).expect("Failed to get uniform location")))
        .collect()
}

pub fn send_mat4(gl: &GL, location_map: &UniformLocationMap, name: &str, mat4: &glm::Mat4) {
    gl.uniform_matrix4fv_with_f32_array(location_map.get(name), false, mat4.as_slice());
}

pub fn send_vec3(gl: &GL, location_map: &UniformLocationMap, name: &str, vec3: &glm::Vec3) {
    gl.uniform3fv_with_f32_array(location_map.get(name), vec3.as_slice());
}

/// 画面のリフレッシュレートに依らず、6 秒で 1 回転する角度を返す。
pub fn get_radians(timestamp: f64) -> f32 {
    (timestamp % 6000.0 / 6000.0) as f32 * consts::TAU
}

pub fn rotate_xyz(radians: f32) -> glm::Mat4 {
    let matrix = glm::rotate_x(&glm::Mat4::identity(), radians);
    let matrix = glm::rotate_y(&matrix, radians);
    glm::rotate_z(&matrix, radians)
}

/// `eye` から原点を見る、射影行列とビュー行列の積を返す。
pub fn get_view_projection_matrix(gl: &GL, eye: &glm::Vec3) -> glm::Mat4 {
    let center = glm::Vec3::new(0.0, 0.0, 0.0);
    let up = glm::Vec3::new(0.0, 1.0, 0.0);
    let view_matrix = glm::look_at(eye, &center, &up);

    let aspect = gl.drawing_buffer_width() as f32 / gl.drawing_buffer_height() as f32;
    let fovy = 45.0 * consts::PI / 180.0;
    let near = 0.1;
    let far = 10.0;

    glm::perspective(aspect, fovy, near, far) * view_matrix
}

/// `send_uniforms` に描画時刻 (ミリ秒) を渡して呼び、描画する処理を毎フレーム繰り返す。
pub fn start_loop(
    gl: GL,
    index_count: i32,
    mut send_uniforms: impl FnMut(&GL, f64) + 'static,
) -> Result<(), JsValue> {
    let closure = Rc::new(RefCell::new(None));
    let clone = closure.clone();
    *clone.borrow_mut() = Some(Closure::<dyn FnMut(f64) -> Result<i32, JsValue>>::new(move |timestamp| {
        send_uniforms(&gl, timestamp);
        draw(&gl, index_count);
        request_animation_frame(closure.borrow().as_ref().unwrap())
    }));
    request_animation_frame(clone.borrow().as_ref().unwrap())?;

    Ok(())
}

fn draw(gl: &GL, index_count: i32) {
    gl.clear_color(0.0, 0.0, 0.0, 1.0);
    gl.clear_depth(1.0);
    gl.clear(GL::COLOR_BUFFER_BIT | GL::DEPTH_BUFFER_BIT);

    gl.draw_elements_with_i32(GL::TRIANGLES, index_count, GL::UNSIGNED_SHORT, 0);
    gl.flush();
}

fn request_animation_frame(
    closure: &Closure<dyn FnMut(f64) -> Result<i32, JsValue>>
) -> Result<i32, JsValue> {
    let window = web_sys::window().unwrap();
    window.request_animation_frame(closure.as_ref().unchecked_ref())
}
