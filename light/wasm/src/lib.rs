use wasm_bindgen::prelude::*;
use webgl_common::*;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let gl = init_gl()?;

    let program = create_program(
        &gl, include_str!("shader/vertex.glsl"), include_str!("shader/fragment.glsl"))?;
    gl.use_program(Some(&program));

    let vertices = get_vertices();
    let colors = get_colors();
    let normals = get_normals();
    let indices = get_indices();

    let vertex_count = vertices.len() as i32 / 3;
    let vao = create_vao(&gl, &[&vertices, &colors, &normals], &[0, 1, 2], &indices, vertex_count)?;
    gl.bind_vertex_array(Some(&vao));

    let location_map = get_uniform_location_map(&gl, &program, &[
        "mvpMatrix",
        "invMatrix",
        "lightDirection",
        "eyeDirection",
        "ambientColor",
    ]);

    start_loop(gl, indices.len() as i32, move |gl, timestamp| {
        let model_matrix = rotate_xyz(get_radians(timestamp));
        let eye = glm::Vec3::new(0.0, 0.0, 3.0);

        send_mat4(gl, &location_map, "mvpMatrix", &(get_view_projection_matrix(gl, &eye) * model_matrix));
        send_mat4(gl, &location_map, "invMatrix", &glm::inverse(&model_matrix));
        send_vec3(gl, &location_map, "lightDirection", &glm::Vec3::new(1.0, 1.0, 1.0));
        send_vec3(gl, &location_map, "eyeDirection", &eye);
        send_vec3(gl, &location_map, "ambientColor", &glm::Vec3::new(0.1, 0.1, 0.1));
    })
}
