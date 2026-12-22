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
    let indices = get_indices();

    let vertex_count = vertices.len() as i32 / 3;
    let vao = create_vao(&gl, &[&vertices, &colors], &[0, 1], &indices, vertex_count)?;
    gl.bind_vertex_array(Some(&vao));

    let location_map = get_uniform_location_map(&gl, &program, &["mvpMatrix"]);

    start_loop(gl, indices.len() as i32, move |gl, timestamp| {
        let axis = glm::Vec3::new(1.0, 1.0, 1.0);
        let model_matrix = glm::rotate(&glm::Mat4::identity(), get_radians(timestamp), &axis);
        let eye = glm::Vec3::new(0.0, 0.0, 3.0);

        send_mat4(gl, &location_map, "mvpMatrix", &(get_view_projection_matrix(gl, &eye) * model_matrix));
    })
}
