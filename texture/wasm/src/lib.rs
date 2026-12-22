use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    WebGl2RenderingContext as GL,
    *,
};
use webgl_common::*;

#[wasm_bindgen(start)]
pub async fn start() -> Result<(), JsValue> {
    let gl = init_gl()?;

    let program = create_program(
        &gl, include_str!("shader/vertex.glsl"), include_str!("shader/fragment.glsl"))?;
    gl.use_program(Some(&program));

    let vertices = get_vertices();
    let normals = get_normals();
    let coordinates = get_coordinates();
    let indices = get_indices();

    let vertex_count = vertices.len() as i32 / 3;
    let vao = create_vao(&gl, &[&vertices, &normals, &coordinates], &[0, 1, 2], &indices, vertex_count)?;
    gl.bind_vertex_array(Some(&vao));

    let texture = create_texture(&gl, "../texture.png").await?;
    gl.active_texture(GL::TEXTURE0);
    gl.bind_texture(GL::TEXTURE_2D, Some(&texture));

    let location_map = get_uniform_location_map(&gl, &program, &[
        "modelMatrix",
        "mvpMatrix",
        "normalMatrix",
        "lightPosition",
        "eyePosition",
        "ambientColor",
        "sampler",
    ]);

    start_loop(gl, indices.len() as i32, move |gl, timestamp| {
        let model_matrix = rotate_xyz(get_radians(timestamp));
        let eye = glm::Vec3::new(0.0, 0.0, 3.0);

        send_mat4(gl, &location_map, "modelMatrix", &model_matrix);
        send_mat4(gl, &location_map, "mvpMatrix", &(get_view_projection_matrix(gl, &eye) * model_matrix));
        send_mat4(gl, &location_map, "normalMatrix", &glm::transpose(&glm::inverse(&model_matrix)));
        send_vec3(gl, &location_map, "lightPosition", &glm::Vec3::new(1.0, 1.0, 1.0));
        send_vec3(gl, &location_map, "eyePosition", &eye);
        send_vec3(gl, &location_map, "ambientColor", &glm::Vec3::new(0.1, 0.1, 0.1));
        gl.uniform1i(location_map.get("sampler"), 0);
    })
}

fn get_coordinates() -> Vec<f32> {
    [
        0.0, 0.0,
        1.0, 0.0,
        1.0, 1.0,
        0.0, 1.0,
    ].repeat(6)
}

async fn create_texture(gl: &GL, path: &str) -> Result<WebGlTexture, JsValue> {
    let texture = gl.create_texture().ok_or("Failed to create texture")?;
    let img = HtmlImageElement::new()?;
    img.set_src(path);
    JsFuture::from(img.decode()).await?;

    gl.bind_texture(GL::TEXTURE_2D, Some(&texture));
    // 画像は上端、テクスチャ座標は下端が原点なので、上下を合わせる。
    gl.pixel_storei(GL::UNPACK_FLIP_Y_WEBGL, 1);
    gl.tex_image_2d_with_u32_and_u32_and_html_image_element(
        GL::TEXTURE_2D, 0, GL::RGBA as i32, GL::RGBA, GL::UNSIGNED_BYTE, &img)?;
    gl.generate_mipmap(GL::TEXTURE_2D);

    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MAG_FILTER, GL::LINEAR as i32);
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MIN_FILTER, GL::LINEAR_MIPMAP_LINEAR as i32);
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_S, GL::REPEAT as i32);
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_T, GL::REPEAT as i32);

    gl.bind_texture(GL::TEXTURE_2D, None);

    Ok(texture)
}
